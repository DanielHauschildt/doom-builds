// The 3D view (chapter 09). A faithful port of the classic column/span renderer.
use crate::defs::*;
use crate::fixed::*;
use crate::game::G;
use crate::wad::*;

pub const SW: usize = 320;
pub const SH: usize = 200;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 20480;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const FF_FULLBRIGHT: i32 = 0x8000;
const FF_FRAMEMASK: i32 = 0x7fff;
const MF_TRANSLATION: u32 = 0x0c00_0000;
const PAD: usize = 512;

const FUZZ: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1,
    1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

const CHECKCOORD: [[usize; 4]; 12] = [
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

pub struct TexInfo {
    pub widthmask: i32,
    pub height: Fixed,
    pub colofs: Vec<usize>,  // address of the column's first byte
    pub collump: Vec<i32>,
    pub relofs: Vec<u32>,
    pub built: bool,
    pub comp_start: usize,   // start of the put-together block in mem
    pub comp_size: usize,    // size of all put-together columns
    pub colcomp: Vec<bool>,  // column comes from the put-together block
}

#[derive(Clone, Copy, Default)]
pub struct SprFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    ScreenH,
    NegOne,
    Open(isize),
}

#[derive(Clone, Copy)]
struct DrawSeg {
    curline: u32,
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
    maskedtexturecol: Clip,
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
    colormap: i32, // -1 shadow, else light table offset
    mobjflags: u32,
}

struct VisPlane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    top: [u8; SW + 2],
    bottom: [u8; SW + 2],
}

#[derive(Clone, Copy, Default)]
struct ClipRange {
    first: i32,
    last: i32,
}

pub struct Rend {
    pub ui_lumps: Option<Box<crate::draw::UiLumps>>,
    pub fb: Vec<u8>,
    pub back: Vec<u8>,
    pub stbg: Vec<u8>,
    pub old: Vec<u8>,
    pub melt: [i32; 320],
    pub colormaps: Vec<u8>,
    lumpmem: Vec<usize>, // lump -> address of its copy (0: not loaded)
    blocks: Vec<Box<[u8]>>,
    lumplen: Vec<u32>,
    pub tex: Vec<TexInfo>,
    pub sprites: Vec<Vec<SprFrame>>,
    firstspritelump: usize,
    spritewidth: Vec<Fixed>,
    spriteoffset: Vec<Fixed>,
    spritetopoffset: Vec<Fixed>,
    flats: Vec<Option<Box<[u8; 4096]>>>,
    pub mask: Vec<u8>,
    pub ovl: Vec<u8>,
    pub stamp: u8,
    pub replica: bool,
    pub owned: bool,
    pub ovl_on: bool,
    pub ovl_used: bool,
    pub has3d: bool,
    pub tail: Vec<crate::exec::Cmd>,
    pub pre: Vec<u8>,
    pub cmds: Vec<crate::exec::Cmd>,
    pub pool: crate::exec::Pool,
    translation: [[u8; 256]; 3],
    pub fuzzpos: usize,
    framecount: u32,
    sectorframe: Vec<u32>,

    // view size
    pub setblocks: i32,
    pub setdetail: i32,
    pub viewwidth: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub detailshift: i32,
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
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    scalelight: [[i32; 48]; 16],
    zlight: [[i32; 128]; 16],

    // per frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: i32, // -1 none, else offset
    basexscale: Fixed,
    baseyscale: Fixed,
    solidsegs: Vec<ClipRange>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    vissprites: Vec<VisSprite>,
    planes: Vec<VisPlane>,
    numplanes: usize,
    openings: Vec<i16>,
    lastopening: usize,
    floorclip: [i16; SW],
    ceilingclip: [i16; SW],
    floorplane: usize, // usize::MAX none
    ceilingplane: usize,
    frontsector: u32,
    curline: u32,
    walllights: i32, // index into scalelight, or -1 fixed

    // wall range state
    rw_x: i32,
    rw_stopx: i32,
    rw_angle1: Angle,
    rw_normalangle: Angle,
    rw_distance: Fixed,
    rw_scale: Fixed,
    rw_scalestep: Fixed,
    rw_offset: Fixed,
    rw_centerangle: Angle,
    rw_midtexturemid: Fixed,
    rw_toptexturemid: Fixed,
    rw_bottomtexturemid: Fixed,
    pixhigh: Fixed,
    pixlow: Fixed,
    pixhighstep: Fixed,
    pixlowstep: Fixed,
    topfrac: Fixed,
    topstep: Fixed,
    bottomfrac: Fixed,
    bottomstep: Fixed,
    spanstart: [i32; SH],
}

#[inline(always)]
fn mb(p: usize) -> u8 {
    unsafe { *(p as *const u8) }
}

#[inline(always)]
fn point_on_side(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> i32 {
    if ldx == 0 {
        if x <= lx {
            return (ldy > 0) as i32;
        }
        return (ldy < 0) as i32;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0) as i32;
        }
        return (ldx > 0) as i32;
    }
    let dx = x.wrapping_sub(lx);
    let dy = y.wrapping_sub(ly);
    if ((ldy ^ ldx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((ldy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fmul(ldy >> 16, dx);
    let right = fmul(dy, ldx >> 16);
    if right < left {
        0
    } else {
        1
    }
}

impl Rend {
    pub fn new(g: &G, threads: usize) -> Box<Rend> {
        let nl = g.wad.len();
        let mut r = Box::new(Rend {
            ui_lumps: None,
            fb: vec![0; SW * SH],
            back: vec![0; SW * SH],
            stbg: vec![0; SW * 32],
            old: vec![0; SW * SH],
            melt: [0; 320],
            colormaps: Vec::new(),
            lumpmem: vec![0; nl],
            blocks: Vec::new(),
            lumplen: vec![0; nl],
            tex: Vec::new(),
            sprites: Vec::new(),
            firstspritelump: 0,
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            flats: (0..nl).map(|_| None).collect(),
            mask: Vec::new(),
            ovl: Vec::new(),
            stamp: 0,
            replica: false,
            owned: true,
            ovl_on: false,
            ovl_used: false,
            has3d: false,
            tail: Vec::new(),
            pre: Vec::new(),
            cmds: Vec::with_capacity(8192),
            pool: crate::exec::Pool::new(threads),
            translation: [[0; 256]; 3],
            fuzzpos: 0,
            framecount: 0,
            sectorframe: Vec::new(),
            setblocks: -1,
            setdetail: -1,
            viewwidth: 0,
            scaledviewwidth: 0,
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
            xtoviewangle: vec![0; SW + 1],
            clipangle: 0,
            yslope: vec![0; SH],
            distscale: vec![0; SW],
            pspritescale: 0,
            pspriteiscale: 0,
            scalelight: [[0; 48]; 16],
            zlight: [[0; 128]; 16],
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: -1,
            basexscale: 0,
            baseyscale: 0,
            solidsegs: vec![ClipRange::default(); 8192],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            planes: Vec::new(),
            numplanes: 0,
            openings: vec![0; MAXOPENINGS * 4 + SW * 8],
            lastopening: 0,
            floorclip: [0; SW],
            ceilingclip: [0; SW],
            floorplane: usize::MAX,
            ceilingplane: usize::MAX,
            frontsector: 0,
            curline: 0,
            walllights: 0,
            rw_x: 0,
            rw_stopx: 0,
            rw_angle1: 0,
            rw_normalangle: 0,
            rw_distance: 0,
            rw_scale: 0,
            rw_scalestep: 0,
            rw_offset: 0,
            rw_centerangle: 0,
            rw_midtexturemid: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            pixhigh: 0,
            pixlow: 0,
            pixhighstep: 0,
            pixlowstep: 0,
            topfrac: 0,
            topstep: 0,
            bottomfrac: 0,
            bottomstep: 0,
            spanstart: [0; SH],
        });
        for _ in 0..MAXVISPLANES {
            r.planes.push(VisPlane {
                height: 0,
                picnum: 0,
                lightlevel: 0,
                minx: 0,
                maxx: 0,
                top: [0xff; SW + 2],
                bottom: [0; SW + 2],
            });
        }
        let cm = g.wad.lump_by_name("COLORMAP");
        r.colormaps = cm.to_vec();
        r.colormaps.resize(34 * 256, 0);
        for i in 0..3 {
            for c in 0..256 {
                r.translation[i][c] = if (0x70..=0x7f).contains(&c) {
                    let base = [0x60u8, 0x40, 0x20][i];
                    base + (c as u8 & 0xf)
                } else {
                    c as u8
                };
            }
        }
        r.init_textures(g);
        r.init_sprites(g);
        r
    }

    /// Copy a lump into its own memory block, followed by zero padding. Returns its address.
    fn load_lump(&mut self, g: &G, l: usize) -> usize {
        if self.lumpmem[l] != 0 {
            return self.lumpmem[l];
        }
        let d = g.wad.lump(l);
        let mut b = vec![0u8; d.len() + PAD].into_boxed_slice();
        b[..d.len()].copy_from_slice(d);
        let addr = b.as_ptr() as usize;
        self.blocks.push(b);
        self.lumpmem[l] = addr;
        self.lumplen[l] = d.len() as u32;
        addr
    }

    /// R_GenerateLookup for all textures (messages and fatal errors come at the start); the columns are made on first use.
    fn init_textures(&mut self, g: &G) {
        for t in 0..g.textures.len() {
            let td = &g.textures[t];
            let width = td.width.max(0) as usize;
            let height = td.height;
            let mut collump = vec![-1i32; width];
            let mut colofs = vec![0u32; width];
            let mut colcomp = vec![false; width];
            let mut defined = vec![false; width];
            let mut patchcount = vec![0u8; width];
            for &(ox, _oy, pi) in &td.patches {
                let lump = g.pnames[pi as usize].unwrap();
                let d = g.wad.lump(lump);
                let pw = rd16(d, 0) as i32;
                let x1 = ox;
                let x2 = x1 + pw;
                let mut x = x1.max(0);
                let xe = x2.min(width as i32);
                while x < xe {
                    let xi = x as usize;
                    patchcount[xi] = patchcount[xi].wrapping_add(1);
                    collump[xi] = lump as i32;
                    let co = rd32(d, 8 + 4 * (x - x1) as usize);
                    colofs[xi] = ((co + 3) as u32) & 0xffff;
                    x += 1;
                }
            }
            let mut compsize: usize = 0;
            for x in 0..width {
                if patchcount[x] == 0 {
                    eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&td.name));
                    break;
                }
                defined[x] = true;
                if patchcount[x] > 1 {
                    collump[x] = -1;
                    colcomp[x] = true;
                    colofs[x] = (compsize as u32) & 0xffff;
                    if compsize > 0x10000 - height as usize {
                        crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", t));
                    }
                    compsize += height.max(0) as usize;
                }
            }
            for x in 0..width {
                if !defined[x] && collump[x] < 0 {
                    // undefined column: first put-together column
                    colcomp[x] = true;
                    colofs[x] = 0;
                }
            }
            let mut j = 1;
            while j * 2 <= td.width {
                j <<= 1;
            }
            self.tex.push(TexInfo {
                widthmask: j - 1,
                height: height << 16,
                colofs: Vec::new(),
                comp_start: 0,
                comp_size: compsize,
                colcomp,
                collump,
                relofs: colofs,
                built: false,
            });
        }
    }

    /// Make the columns of a texture (chapter 03 §4.2, chapter 09 §7).
    fn build_texture(&mut self, g: &G, t: usize) {
        let td = &g.textures[t];
        let width = td.width.max(0) as usize;
        let height = td.height;
        let compsize = self.tex[t].comp_size;
        let n = (compsize + 7) & !7;
        let mut block = vec![0u8; n + 24 + PAD].into_boxed_slice();
        for &(ox, oy, pi) in td.patches.iter() {
            let lump = g.pnames[pi as usize].unwrap();
            let d = g.wad.lump(lump);
            let pw = rd16(d, 0) as i32;
            let x1 = ox;
            let x2 = x1 + pw;
            let mut x = x1.max(0);
            let xe = x2.min(width as i32);
            while x < xe {
                let xi = x as usize;
                if self.tex[t].colcomp[xi] {
                    let co = rd32(d, 8 + 4 * (x - x1) as usize) as usize;
                    let base = self.tex[t].relofs[xi] as usize;
                    let mut p = co;
                    while p < d.len() && d[p] != 0xff {
                        let topdelta = d[p] as i32;
                        let len = *d.get(p + 1).unwrap_or(&0) as i32;
                        let mut position = oy + topdelta;
                        let mut count = len;
                        if position < 0 {
                            count += position;
                            position = 0;
                        }
                        if position + count > height {
                            count = height - position;
                        }
                        if count > 0 {
                            for k in 0..count as usize {
                                let s = *d.get(p + 3 + k).unwrap_or(&0);
                                block[base + position as usize + k] = s;
                            }
                        }
                        p += len as usize + 4;
                    }
                }
                x += 1;
            }
        }
        block[n..n + 4].copy_from_slice(&((n + 40) as u32).to_le_bytes());
        block[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
        block[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
        let comp_start = block.as_ptr() as usize;
        self.blocks.push(block);
        let mut abs = vec![0usize; width];
        for x in 0..width {
            if self.tex[t].colcomp[x] {
                abs[x] = comp_start + self.tex[t].relofs[x] as usize;
            } else {
                let l = self.tex[t].collump[x] as usize;
                abs[x] = self.load_lump(g, l) + self.tex[t].relofs[x] as usize;
            }
        }
        let ti = &mut self.tex[t];
        ti.colofs = abs;
        ti.comp_start = comp_start;
        ti.built = true;
    }

    fn init_sprites(&mut self, g: &G) {
        let s_start = g.wad.get_num("S_START");
        let s_end = g.wad.get_num("S_END");
        self.firstspritelump = s_start + 1;
        let numl = s_end - s_start - 1;
        for i in 0..numl {
            let l = self.firstspritelump + i;
            let d = g.wad.lump(l);
            if d.len() >= 8 {
                self.spritewidth.push((rd16(d, 0) as i32) << 16);
                self.spriteoffset.push((rd16(d, 4) as i32) << 16);
                self.spritetopoffset.push((rd16(d, 6) as i32) << 16);
            } else {
                self.spritewidth.push(0);
                self.spriteoffset.push(0);
                self.spritetopoffset.push(0);
            }
        }
        for name in crate::data::SPRNAMES.iter() {
            let nb = name.as_bytes();
            let mut tmp: Vec<(i32, SprFrame)> = vec![(-1, SprFrame { rotate: false, lump: [-1; 8], flip: [false; 8] }); 29];
            let mut maxframe: i32 = -1;
            for l in s_start + 1..s_end {
                let ln = g.wad.lumps[l].name;
                let up = |c: u8| c.to_ascii_uppercase();
                if (0..4).all(|k| up(ln[k]) == nb[k]) {
                    let li = (l - self.firstspritelump) as i32;
                    install(&mut tmp, &mut maxframe, li, ln[4] as i32 - 'A' as i32, ln[5] as i32 - '0' as i32, false, name);
                    if ln[6] != 0 {
                        install(&mut tmp, &mut maxframe, li, ln[6] as i32 - 'A' as i32, ln[7] as i32 - '0' as i32, true, name);
                    }
                }
            }
            let mut frames = Vec::new();
            if maxframe >= 0 {
                for f in 0..=maxframe as usize {
                    match tmp[f].0 {
                        -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, (f as u8 + b'A') as char)),
                        0 => {}
                        _ => {
                            for rr in 0..8 {
                                if tmp[f].1.lump[rr] == -1 {
                                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", name, (f as u8 + b'A') as char));
                                }
                            }
                        }
                    }
                    frames.push(tmp[f].1);
                }
            }
            self.sprites.push(frames);
        }

        fn install(tmp: &mut [(i32, SprFrame)], maxframe: &mut i32, lump: i32, frame: i32, rot: i32, flipped: bool, name: &str) {
            if !(0..29).contains(&frame) || !(0..=8).contains(&rot) {
                crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
            }
            let f = frame as usize;
            if frame > *maxframe {
                *maxframe = frame;
            }
            if rot == 0 {
                if tmp[f].0 == 0 {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, (f as u8 + b'A') as char));
                }
                if tmp[f].0 == 1 {
                    crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, (f as u8 + b'A') as char));
                }
                tmp[f].0 = 0;
                tmp[f].1.rotate = false;
                for r in 0..8 {
                    tmp[f].1.lump[r] = lump;
                    tmp[f].1.flip[r] = flipped;
                }
                return;
            }
            if tmp[f].0 == 0 {
                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, (f as u8 + b'A') as char));
            }
            tmp[f].0 = 1;
            tmp[f].1.rotate = true;
            let r = (rot - 1) as usize;
            if tmp[f].1.lump[r] != -1 {
                crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, (f as u8 + b'A') as char, (b'1' + r as u8) as char));
            }
            tmp[f].1.lump[r] = lump;
            tmp[f].1.flip[r] = flipped;
        }
    }

    fn flat(&mut self, g: &G, lump: i32) -> usize {
        let l = lump as usize;
        if l >= self.flats.len() {
            crate::fatal(&format!("W_CacheLumpNum: {} >= numlumps", l));
        }
        if self.flats[l].is_none() {
            let mut b = Box::new([0u8; 4096]);
            let d = g.wad.lump(l);
            let n = d.len().min(4096);
            b[..n].copy_from_slice(&d[..n]);
            self.flats[l] = Some(b);
        }
        self.flats[l].as_ref().unwrap().as_ptr() as usize
    }

    /// Execute the recorded drawing commands.
    pub fn flush(&mut self) {
        let job = crate::exec::Job {
            cmds: self.cmds.as_ptr(),
            ncmds: self.cmds.len(),
            fb: self.fb.as_mut_ptr(),
            mem: std::ptr::null(),
            colormaps: self.colormaps.as_ptr(),
            flats: self.flats.as_ptr() as *const *const u8,
            trans: self.translation.as_ptr() as *const u8,
            detailshift: self.detailshift,
            viewwindowx: self.viewwindowx,
            viewwindowy: self.viewwindowy,
            viewwidth: self.viewwidth,
            mask: std::ptr::null_mut(),
            stamp: 0,
        };
        self.has3d = true;
        if self.replica {
            // frames made by a copy of the game: commands from the first shadow on are drawn later, in order of the frames
            let first = self.cmds.iter().position(|c| c.kind == crate::exec::K_FUZZ).unwrap_or(self.cmds.len());
            let job = crate::exec::Job { ncmds: first, mask: self.mask.as_mut_ptr(), stamp: self.stamp, ..job };
            unsafe { crate::exec::execute(&job, 0, self.viewwidth) };
            self.tail.clear();
            self.tail.extend_from_slice(&self.cmds[first..]);
            if !self.tail.is_empty() {
                self.pre.clear();
                self.pre.extend_from_slice(&self.fb);
            }
            self.cmds.clear();
            return;
        }
        self.pool.run(&job);
        self.cmds.clear();
    }

    /// Pointers to the data that drawing commands refer to (stable for the life of this renderer).
    pub fn job_template(&self) -> crate::exec::Job {
        crate::exec::Job {
            cmds: std::ptr::null(),
            ncmds: 0,
            fb: std::ptr::null_mut(),
            mem: std::ptr::null(),
            colormaps: self.colormaps.as_ptr(),
            flats: self.flats.as_ptr() as *const *const u8,
            trans: self.translation.as_ptr() as *const u8,
            detailshift: self.detailshift,
            viewwindowx: self.viewwindowx,
            viewwindowy: self.viewwindowy,
            viewwidth: self.viewwidth,
            mask: std::ptr::null_mut(),
            stamp: 0,
        }
    }

    pub fn sprite_lump(&self, l: i32) -> usize {
        self.firstspritelump + l as usize
    }

    /// Address of a texture column (R_GetColumn).
    #[inline(always)]
    fn get_column(&mut self, g: &G, tex: i32, col: i32) -> usize {
        if !self.tex[tex as usize].built {
            self.build_texture(g, tex as usize);
        }
        let t = &self.tex[tex as usize];
        let c = (col & t.widthmask) as usize;
        t.colofs[c]
    }

    // ------------------------------------------------------------------ view size
    pub fn execute_set_view_size(&mut self, setblocks: i32, detail: i32) {
        self.setblocks = setblocks;
        self.setdetail = detail;
        if setblocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = setblocks * 32;
            self.viewheight = (setblocks * 168 / 10) & !7;
        }
        self.detailshift = detail;
        self.viewwidth = self.scaledviewwidth >> detail;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (SW as i32 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SW as i32 { 0 } else { (SH as i32 - 32 - self.viewheight) >> 1 };
        // texture mapping
        let focallength = fdiv(self.centerxfrac, finetangent(3072));
        for i in 0..4096 {
            let tan = finetangent(i);
            let t = if tan > FRACUNIT * 2 {
                -1
            } else if tan < -FRACUNIT * 2 {
                self.viewwidth + 1
            } else {
                let t = fmul(tan, focallength);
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
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / SW as i32;
        self.pspriteiscale = FRACUNIT * SW as i32 / self.viewwidth;
        for i in 0..self.viewheight as usize {
            let dy = (((i as i32) - self.viewheight / 2) << 16) + FRACUNIT / 2;
            self.yslope[i] = fdiv((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy.wrapping_abs());
        }
        for i in 0..self.viewwidth as usize {
            let cosadj = finecosine((self.xtoviewangle[i] >> ANGLETOFINESHIFT) as usize).wrapping_abs();
            self.distscale[i] = fdiv(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let startmap = (15 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * SW as i32 / (self.viewwidth << self.detailshift) / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, 31) * 256;
            }
            for j in 0..128 {
                let scale = fdiv(SW as i32 / 2 * FRACUNIT, (j + 1) << 20) >> 12;
                let level = startmap - scale / 2;
                self.zlight[i as usize][j as usize] = level.clamp(0, 31) * 256;
            }
        }
    }

    // ------------------------------------------------------------------ frame
    pub fn render_player_view(&mut self, g: &mut G, pnum: usize) {
        let p = &g.players[pnum];
        let mo = &g.mobjs[p.mo as usize];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = sin_a(self.viewangle);
        self.viewcos = cos_a(self.viewangle);
        self.fixedcolormap = if p.fixedcolormap != 0 { p.fixedcolormap * 256 } else { -1 };
        self.framecount = self.framecount.wrapping_add(1);
        if self.sectorframe.len() != g.sectors.len() {
            self.sectorframe = vec![0; g.sectors.len()];
        }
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
        self.numplanes = 0;
        self.lastopening = 0;
        let angle = self.viewangle.wrapping_sub(ANG90);
        self.basexscale = fdiv(cos_a(angle), self.centerxfrac);
        self.baseyscale = fdiv(sin_a(angle), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();

        let start = g.nodes.len() as i32 - 1;
        self.render_bsp_node(g, start);
        if self.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(g);
        self.draw_masked(g, pnum);
        self.flush();
    }

    fn render_bsp_node(&mut self, g: &mut G, bspnum: i32) {
        let mut bsp = bspnum;
        loop {
            if bsp == -1 {
                self.subsector(g, 0);
                return;
            }
            if bsp as u32 & NF_SUBSECTOR as u32 != 0 {
                self.subsector(g, (bsp as u32 & !(NF_SUBSECTOR as u32)) as usize);
                return;
            }
            let node = g.nodes[bsp as usize];
            let side = point_on_side(self.viewx, self.viewy, node.x, node.y, node.dx, node.dy) as usize;
            self.render_bsp_node(g, node.children[side] as i32);
            if !self.check_bbox(&node.bbox[side ^ 1]) {
                return;
            }
            bsp = node.children[side ^ 1] as i32;
        }
    }

    fn check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        let boxx = if self.viewx <= bspcoord[BOXLEFT] {
            0
        } else if self.viewx < bspcoord[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bspcoord[BOXTOP] {
            0
        } else if self.viewy > bspcoord[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let cc = CHECKCOORD[boxpos];
        let x1 = bspcoord[cc[0]];
        let y1 = bspcoord[cc[1]];
        let x2 = bspcoord[cc[2]];
        let y2 = bspcoord[cc[3]];
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > self.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(self.clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > self.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(self.clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let sx1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let mut sx2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut start = 0;
        while self.solidsegs[start].last < sx2 {
            start += 1;
        }
        if sx1 >= self.solidsegs[start].first && sx2 <= self.solidsegs[start].last {
            return false;
        }
        true
    }

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32, sky: i32) -> usize {
        if picnum == sky {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.numplanes {
            let p = &self.planes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel, SW as i32, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.numplanes == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        let i = self.numplanes;
        self.numplanes += 1;
        let p = &mut self.planes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = minx;
        p.maxx = maxx;
        p.top = [0xff; SW + 2];
        i
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.planes[pl];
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
            let p = &mut self.planes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, light) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, light, start, stop)
    }

    fn subsector(&mut self, g: &mut G, num: usize) {
        let sub = g.subsectors[num];
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &g.sectors[fs as usize];
        let sky = g.skyflatnum;
        self.floorplane = if sec.floorheight < self.viewz {
            self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel as i32, sky)
        } else {
            usize::MAX
        };
        let sec = &g.sectors[fs as usize];
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == sky {
            self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel as i32, sky)
        } else {
            usize::MAX
        };
        self.add_sprites(g, fs);
        for i in 0..sub.numlines {
            self.add_line(g, sub.firstline + i);
        }
        if self.newend > 32 {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &mut G, line: u32) {
        self.curline = line;
        let seg = g.segs[line as usize];
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, seg.v1.x, seg.v1.y);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if x1 == x2 {
            return;
        }
        if seg.backsector == NONE {
            self.clip_solid(g, x1, x2 - 1);
            return;
        }
        let front = &g.sectors[self.frontsector as usize];
        let back = &g.sectors[seg.backsector as usize];
        if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
            self.clip_solid(g, x1, x2 - 1);
            return;
        }
        if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
            self.clip_pass(g, x1, x2 - 1);
            return;
        }
        if back.ceilingpic == front.ceilingpic
            && back.floorpic == front.floorpic
            && back.lightlevel == front.lightlevel
            && g.sides[seg.sidedef as usize].midtexture == 0
        {
            return;
        }
        self.clip_pass(g, x1, x2 - 1);
    }

    fn clip_solid(&mut self, g: &mut G, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(g, first, last);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() {
                    crate::fatal("R_ClipSolidWallSegment: solidsegs overflow");
                }
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let f = self.solidsegs[start].first;
            self.store_wall_range(g, first, f - 1);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].first - 1 {
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(g, a, b);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].last + 1;
            self.store_wall_range(g, a, last);
            self.solidsegs[start].last = last;
        }
        if next == start {
            return;
        }
        // the original copies one entry too many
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

    fn clip_pass(&mut self, g: &mut G, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(g, first, last);
                return;
            }
            let f = self.solidsegs[start].first;
            self.store_wall_range(g, first, f - 1);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(g, a, b);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(g, a, last);
    }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 {
            return 0;
        }
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let idx = (fdiv(dy, dx) >> 5) as u32;
        let angle = crate::data::ARCTAN[idx as usize].wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fdiv(dx, finesine(angle as usize))
    }

    fn scale_from_global_angle(&self, visangle: Angle) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle));
        let sinea = sin_a(anglea);
        let sineb = sin_a(angleb);
        let num = fmul(self.projection, sineb) << self.detailshift;
        let den = fmul(self.rw_distance, sinea);
        if den > num >> 16 {
            let s = fdiv(num, den);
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

    fn store_wall_range(&mut self, g: &mut G, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = g.segs[self.curline as usize];
        let side = g.sides[seg.sidedef as usize];
        let linedef = seg.linedef as usize;
        g.lines[linedef].flags |= ML_MAPPED;
        let lflags = g.lines[linedef].flags;
        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = sin_a(distangle);
        self.rw_distance = fmul(hyp, sineval);
        self.rw_x = start;
        self.rw_stopx = stop + 1;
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
            maskedtexturecol: Clip::None,
        };
        self.rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        ds.scale1 = self.rw_scale;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            self.rw_scalestep = ds.scale2.wrapping_sub(self.rw_scale) / (stop - start);
            ds.scalestep = self.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let front = g.sectors[self.frontsector as usize].clone();
        let sky = g.skyflatnum;
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let markfloor;
        let markceiling;
        let mut maskedcol: isize = 0;
        if seg.backsector == NONE {
            midtexture = g.texturetranslation[side.midtexture as usize];
            markfloor = true;
            markceiling = true;
            if lflags & ML_DONTPEGBOTTOM != 0 {
                let vtop = front.floorheight.wrapping_add(self.tex[side.midtexture as usize].height);
                self.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
            } else {
                self.rw_midtexturemid = worldtop;
            }
            self.rw_midtexturemid = self.rw_midtexturemid.wrapping_add(side.rowoffset);
            ds.silhouette = SIL_BOTH;
            ds.sprtopclip = Clip::ScreenH;
            ds.sprbottomclip = Clip::NegOne;
            ds.bsilheight = i32::MAX;
            ds.tsilheight = i32::MIN;
        } else {
            let back = &g.sectors[seg.backsector as usize];
            if front.floorheight > back.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = front.floorheight;
            } else if back.floorheight > self.viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = i32::MAX;
            }
            if front.ceilingheight < back.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = front.ceilingheight;
            } else if back.ceilingheight < self.viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = i32::MIN;
            }
            if back.ceilingheight <= front.floorheight {
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.silhouette |= SIL_BOTTOM;
            }
            if back.floorheight >= front.ceilingheight {
                ds.sprtopclip = Clip::ScreenH;
                ds.tsilheight = i32::MIN;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
            worldlow = back.floorheight.wrapping_sub(self.viewz);
            if front.ceilingpic == sky && back.ceilingpic == sky {
                worldtop = worldhigh;
            }
            let mut mf = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
            let mut mc = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
            if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                mf = true;
                mc = true;
            }
            markfloor = mf;
            markceiling = mc;
            if worldhigh < worldtop {
                toptexture = g.texturetranslation[side.toptexture as usize];
                if lflags & ML_DONTPEGTOP != 0 {
                    self.rw_toptexturemid = worldtop;
                } else {
                    let vtop = back.ceilingheight.wrapping_add(self.tex[side.toptexture as usize].height);
                    self.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                }
            }
            if worldlow > worldbottom {
                bottomtexture = g.texturetranslation[side.bottomtexture as usize];
                if lflags & ML_DONTPEGBOTTOM != 0 {
                    self.rw_bottomtexturemid = worldtop;
                } else {
                    self.rw_bottomtexturemid = worldlow;
                }
            }
            self.rw_toptexturemid = self.rw_toptexturemid.wrapping_add(side.rowoffset);
            self.rw_bottomtexturemid = self.rw_bottomtexturemid.wrapping_add(side.rowoffset);
            if side.midtexture != 0 {
                maskedtexture = true;
                maskedcol = self.lastopening as isize - self.rw_x as isize;
                ds.maskedtexturecol = Clip::Open(maskedcol);
                self.lastopening += (self.rw_stopx - self.rw_x) as usize;
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        if segtextured {
            let mut offsetangle = self.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = sin_a(offsetangle);
            self.rw_offset = fmul(hyp, sineval);
            if self.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                self.rw_offset = self.rw_offset.wrapping_neg();
            }
            self.rw_offset = self.rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            self.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            if self.fixedcolormap < 0 {
                let mut lightnum = (front.lightlevel as i32 >> 4) + self.extralight;
                if seg.v1.y == seg.v2.y {
                    lightnum -= 1;
                } else if seg.v1.x == seg.v2.x {
                    lightnum += 1;
                }
                self.walllights = lightnum.clamp(0, 15);
            }
        }
        let markfloor = markfloor && front.floorheight < self.viewz;
        let markceiling = markceiling && !(front.ceilingheight <= self.viewz && front.ceilingpic != sky);
        worldtop >>= 4;
        worldbottom >>= 4;
        self.topstep = fmul(self.rw_scalestep, worldtop).wrapping_neg();
        self.topfrac = (self.centeryfrac >> 4).wrapping_sub(fmul(worldtop, self.rw_scale));
        self.bottomstep = fmul(self.rw_scalestep, worldbottom).wrapping_neg();
        self.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fmul(worldbottom, self.rw_scale));
        if seg.backsector != NONE {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                self.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fmul(worldhigh, self.rw_scale));
                self.pixhighstep = fmul(self.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                self.pixlow = (self.centeryfrac >> 4).wrapping_sub(fmul(worldlow, self.rw_scale));
                self.pixlowstep = fmul(self.rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling {
            self.ceilingplane = self.check_plane(self.ceilingplane, self.rw_x, self.rw_stopx - 1);
        }
        if markfloor {
            self.floorplane = self.check_plane(self.floorplane, self.rw_x, self.rw_stopx - 1);
        }
        self.render_seg_loop(
            g,
            segtextured,
            midtexture,
            toptexture,
            bottomtexture,
            maskedtexture,
            maskedcol,
            markceiling,
            markfloor,
        );
        let n = (self.rw_stopx - start) as usize;
        if ((ds.silhouette & SIL_TOP) != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            let lo = self.lastopening;
            for i in 0..n {
                self.openings[lo + i] = self.ceilingclip[start as usize + i];
            }
            ds.sprtopclip = Clip::Open(lo as isize - start as isize);
            self.lastopening += n;
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            let lo = self.lastopening;
            for i in 0..n {
                self.openings[lo + i] = self.floorclip[start as usize + i];
            }
            ds.sprbottomclip = Clip::Open(lo as isize - start as isize);
            self.lastopening += n;
        }
        if self.lastopening + SW * 3 > self.openings.len() {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    #[allow(clippy::too_many_arguments)]
    fn render_seg_loop(
        &mut self,
        g: &G,
        segtextured: bool,
        midtexture: i32,
        toptexture: i32,
        bottomtexture: i32,
        maskedtexture: bool,
        maskedcol: isize,
        markceiling: bool,
        markfloor: bool,
    ) {
        let cp = self.ceilingplane;
        let fp = self.floorplane;
        while self.rw_x < self.rw_stopx {
            let x = self.rw_x as usize;
            let cclip = self.ceilingclip[x] as i32;
            let fclip = self.floorclip[x] as i32;
            let mut yl = (self.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < cclip + 1 {
                yl = cclip + 1;
            }
            if markceiling {
                let top = cclip + 1;
                let mut bottom = yl - 1;
                if bottom >= fclip {
                    bottom = fclip - 1;
                }
                if top <= bottom {
                    self.planes[cp].top[x + 1] = top as u8;
                    self.planes[cp].bottom[x + 1] = bottom as u8;
                }
            }
            let mut yh = self.bottomfrac >> HEIGHTBITS;
            if yh >= fclip {
                yh = fclip - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = fclip - 1;
                if top <= cclip {
                    top = cclip + 1;
                }
                if top <= bottom {
                    self.planes[fp].top[x + 1] = top as u8;
                    self.planes[fp].bottom[x + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0;
            let mut iscale = 0;
            if segtextured {
                let angle = (self.rw_centerangle.wrapping_add(self.xtoviewangle[x])) >> ANGLETOFINESHIFT;
                texturecolumn = self.rw_offset.wrapping_sub(fmul(finetangent(angle as usize), self.rw_distance)) >> 16;
                let mut index = (self.rw_scale as u32 >> 12) as usize;
                if index >= 48 {
                    index = 47;
                }
                cmap = if self.fixedcolormap >= 0 { self.fixedcolormap } else { self.scalelight[self.walllights as usize][index] };
                iscale = (0xffff_ffffu32 / self.rw_scale as u32) as i32;
            }
            if midtexture != 0 {
                let src = self.get_column(g, midtexture, texturecolumn);
                self.draw_column(x as i32, yl, yh, iscale, self.rw_midtexturemid, src, cmap);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = self.pixhigh >> HEIGHTBITS;
                    self.pixhigh = self.pixhigh.wrapping_add(self.pixhighstep);
                    if mid >= fclip {
                        mid = fclip - 1;
                    }
                    if mid >= yl {
                        let src = self.get_column(g, toptexture, texturecolumn);
                        self.draw_column(x as i32, yl, mid, iscale, self.rw_toptexturemid, src, cmap);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (self.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    self.pixlow = self.pixlow.wrapping_add(self.pixlowstep);
                    let cc = self.ceilingclip[x] as i32;
                    if mid <= cc {
                        mid = cc + 1;
                    }
                    if mid <= yh {
                        let src = self.get_column(g, bottomtexture, texturecolumn);
                        self.draw_column(x as i32, mid, yh, iscale, self.rw_bottomtexturemid, src, cmap);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(maskedcol + x as isize) as usize] = texturecolumn as i16;
                }
            }
            self.rw_scale = self.rw_scale.wrapping_add(self.rw_scalestep);
            self.topfrac = self.topfrac.wrapping_add(self.topstep);
            self.bottomfrac = self.bottomfrac.wrapping_add(self.bottomstep);
            self.rw_x += 1;
        }
    }

    #[inline(always)]
    fn dest(&self, x: i32, y: i32) -> usize {
        (y + self.viewwindowy) as usize * SW + (self.viewwindowx + (x << self.detailshift)) as usize
    }

    /// R_DrawColumn: rows yl..=yh of view column x.
    #[inline]
    fn draw_column(&mut self, x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, src: usize, cmap: i32) {
        let count = yh - yl;
        if count < 0 {
            return;
        }
        if yl < 0 || yh >= SH as i32 {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        self.cmds.push(crate::exec::Cmd { kind: crate::exec::K_COL, aux: 0, x: x as u16, yl: yl as i16, yh: yh as i16, a: frac, b: iscale, src: src, cmap: cmap as u32 });
    }

    // ------------------------------------------------------------------ planes
    fn draw_planes(&mut self, g: &G) {
        for i in 0..self.numplanes {
            if self.planes[i].minx > self.planes[i].maxx {
                continue;
            }
            if self.planes[i].picnum == g.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                let cmap = if self.fixedcolormap >= 0 { 0 } else { 0 };
                for x in self.planes[i].minx..=self.planes[i].maxx {
                    let yl = self.planes[i].top[(x + 1) as usize] as i32;
                    let yh = self.planes[i].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let src = self.get_column(g, g.skytexture, angle as i32);
                        self.draw_column(x, yl, yh, iscale, 100 * FRACUNIT, src, cmap);
                    }
                }
                continue;
            }
            let pic = self.planes[i].picnum;
            let tr = if pic >= 0 && (pic as usize) < g.flattranslation.len() { g.flattranslation[pic as usize] } else { pic };
            let lump = g.firstflat + tr;
            let flat = self.flat(g, lump);
            let planeheight = self.planes[i].height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((self.planes[i].lightlevel >> 4) + self.extralight).clamp(0, 15);
            let minx = self.planes[i].minx;
            let maxx = self.planes[i].maxx;
            self.planes[i].top[(maxx + 2) as usize] = 0xff;
            self.planes[i].top[minx as usize] = 0xff;
            for x in minx..=maxx + 1 {
                let p = &self.planes[i];
                let t1 = p.top[x as usize] as i32;
                let b1 = p.bottom[x as usize] as i32;
                let t2 = p.top[(x + 1) as usize] as i32;
                let b2 = p.bottom[(x + 1) as usize] as i32;
                self.make_spans(x, t1, b1, t2, b2, planeheight, light, flat);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, ph: Fixed, light: i32, flat: usize) {
        while t1 < t2 && t1 <= b1 {
            self.map_plane(t1, self.spanstart[t1 as usize], x - 1, ph, light, flat);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            self.map_plane(b1, self.spanstart[b1 as usize], x - 1, ph, light, flat);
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

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32, ph: Fixed, light: i32, flat: usize) {
        let distance = fmul(ph, self.yslope[y as usize]);
        let xstep = fmul(distance, self.basexscale);
        let ystep = fmul(distance, self.baseyscale);
        let length = fmul(distance, self.distscale[x1 as usize]);
        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]);
        let xfrac = self.viewx.wrapping_add(fmul(cos_a(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fmul(sin_a(angle), length));
        let cmap = if self.fixedcolormap >= 0 {
            self.fixedcolormap
        } else {
            let mut index = (distance as u32 >> 20) as usize;
            if index >= 128 {
                index = 127;
            }
            self.zlight[light as usize][index]
        };
        let pack = |a: i32, b: i32| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
        let pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        if x2 < x1 {
            return;
        }
        self.cmds.push(crate::exec::Cmd { kind: crate::exec::K_SPAN, aux: 0, x: x1 as u16, yl: y as i16, yh: x2 as i16, a: pos as i32, b: step as i32, src: flat, cmap: cmap as u32 });
    }

    // ------------------------------------------------------------------ sprites
    fn add_sprites(&mut self, g: &G, sec: u32) {
        if self.sectorframe[sec as usize] == self.framecount {
            return;
        }
        self.sectorframe[sec as usize] = self.framecount;
        let lightnum = ((g.sectors[sec as usize].lightlevel as i32 >> 4) + self.extralight).clamp(0, 15);
        let mut t = g.sectors[sec as usize].thinglist;
        while t != NONE {
            self.project_sprite(g, t, lightnum);
            t = g.mobjs[t as usize].snext;
        }
    }

    fn project_sprite(&mut self, g: &G, th: u32, lightnum: i32) {
        let thing = &g.mobjs[th as usize];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fmul(tr_x, self.viewcos);
        let gyt = fmul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fdiv(self.projection, tz);
        let gxt = fmul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fmul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        if thing.sprite < 0 || thing.sprite as usize >= self.sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", thing.sprite));
        }
        let sprdef = &self.sprites[thing.sprite as usize];
        let fr = thing.frame & FF_FRAMEMASK;
        if fr as usize >= sprdef.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", thing.sprite, thing.frame));
        }
        let sprframe = &sprdef[fr as usize];
        let (lump, flip) = if sprframe.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9))) >> 29;
            (sprframe.lump[rot as usize], sprframe.flip[rot as usize])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let l = lump as usize;
        tx = tx.wrapping_sub(self.spriteoffset[l]);
        let x1 = (self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(self.spritewidth[l]);
        let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = thing.z.wrapping_add(self.spritetopoffset[l]);
        let vx1 = if x1 < 0 { 0 } else { x1 };
        let vx2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fdiv(FRACUNIT, xscale);
        let (mut startfrac, xiscale) = if flip { (self.spritewidth[l] - 1, iscale.wrapping_neg()) } else { (0, iscale) };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }
        let colormap = if thing.flags & crate::data::MF_SHADOWED != 0 {
            -1
        } else if self.fixedcolormap >= 0 {
            self.fixedcolormap
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            0
        } else {
            let mut index = xscale >> (12 - self.detailshift);
            if index >= 48 {
                index = 47;
            }
            self.scalelight[lightnum as usize][index as usize]
        };
        self.vissprites.push(VisSprite {
            x1: vx1,
            x2: vx2,
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt,
            startfrac,
            scale: xscale << self.detailshift,
            xiscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: lump,
            colormap,
            mobjflags: thing.flags,
        });
    }

    #[inline(always)]
    fn clipval(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::None => 0,
            Clip::ScreenH => self.viewheight,
            Clip::NegOne => -1,
            Clip::Open(b) => self.openings[(b + x as isize) as usize] as i32,
        }
    }

    fn draw_masked(&mut self, g: &mut G, pnum: usize) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for &i in &order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, &spr);
        }
        for d in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[d].maskedtexturecol != Clip::None {
                let (x1, x2) = (self.drawsegs[d].x1, self.drawsegs[d].x2);
                self.render_masked_seg_range(g, d, x1, x2);
            }
        }
        self.draw_player_sprites(g, pnum);
    }

    fn draw_sprite(&mut self, g: &G, spr: &VisSprite) {
        let mut clipbot = [-2i16; SW];
        let mut cliptop = [-2i16; SW];
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == Clip::None) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let behind = scale < spr.scale || (lowscale < spr.scale && {
                let s = &g.segs[ds.curline as usize];
                point_on_side(spr.gx, spr.gy, s.v1.x, s.v1.y, s.v2.x.wrapping_sub(s.v1.x), s.v2.y.wrapping_sub(s.v1.y)) == 0
            });
            if behind {
                if ds.maskedtexturecol != Clip::None {
                    self.render_masked_seg_range(g, d, r1, r2);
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
            for r in r1..=r2 {
                let ru = r as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[ru] == -2 {
                    clipbot[ru] = self.clipval(ds.sprbottomclip, r) as i16;
                }
                if sil & SIL_TOP != 0 && cliptop[ru] == -2 {
                    cliptop[ru] = self.clipval(ds.sprtopclip, r) as i16;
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
        self.draw_vis_sprite(g, spr, &cliptop, &clipbot);
    }

    fn draw_vis_sprite(&mut self, g: &G, vis: &VisSprite, cliptop: &[i16; SW], clipbot: &[i16; SW]) {
        let l = vis.patch as usize;
        let lump = self.firstspritelump + l;
        let base = self.load_lump(g, lump);
        let len = self.lumplen[lump] as usize;
        let trans = if vis.colormap >= 0 && vis.mobjflags & MF_TRANSLATION != 0 {
            ((vis.mobjflags & MF_TRANSLATION) >> 26) as i32
        } else {
            0
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let mut frac = vis.startfrac;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(vis.texturemid, spryscale));
        let width = unsafe { (base as *const i16).read_unaligned() } as i32;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> 16;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = unsafe { ((base + 8 + 4 * texturecolumn as usize) as *const i32).read_unaligned() } as usize;
            let col = base + co;
            self.draw_masked_column(
                x,
                col,
                base + len,
                sprtopscreen,
                spryscale,
                iscale,
                vis.texturemid,
                vis.colormap,
                trans,
                cliptop[x as usize] as i32,
                clipbot[x as usize] as i32,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    /// R_DrawMaskedColumn. `col` is the position of the column's first strip head; headers at or after `end` stop.
    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &mut self,
        x: i32,
        mut col: usize,
        end: usize,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        iscale: Fixed,
        basetexturemid: Fixed,
        colormap: i32,
        trans: i32,
        ceil: i32,
        floor: i32,
    ) {
        while col < end && mb(col) != 0xff {
            let topdelta = mb(col) as i32;
            let length = mb(col + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> 16;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> 16;
            if yh >= floor {
                yh = floor - 1;
            }
            if yl <= ceil {
                yl = ceil + 1;
            }
            if yl <= yh {
                let texturemid = basetexturemid.wrapping_sub(topdelta << 16);
                let src = col + 3;
                if colormap < 0 {
                    self.draw_fuzz_column(x, yl, yh);
                } else if trans != 0 {
                    self.draw_trans_column(x, yl, yh, iscale, texturemid, src, colormap, trans);
                } else {
                    self.draw_column(x, yl, yh, iscale, texturemid, src, colormap);
                }
            }
            col += length as usize + 4;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_trans_column(&mut self, x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, src: usize, cmap: i32, trans: i32) {
        let count = yh - yl;
        if count < 0 {
            return;
        }
        if yl < 0 || yh >= SH as i32 {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        self.cmds.push(crate::exec::Cmd { kind: crate::exec::K_TRANS, aux: trans as u8, x: x as u16, yl: yl as i16, yh: yh as i16, a: frac, b: iscale, src: src, cmap: cmap as u32 });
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
        if yl < 0 || yh >= SH as i32 {
            crate::fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, x));
        }
        self.cmds.push(crate::exec::Cmd { kind: crate::exec::K_FUZZ, aux: 0, x: x as u16, yl: yl as i16, yh: yh as i16, a: self.fuzzpos as i32, b: 0, src: 0, cmap: 0 });
        self.fuzzpos = (self.fuzzpos + count as usize + 1) % 50;
    }

    fn render_masked_seg_range(&mut self, g: &G, d: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[d];
        let seg = g.segs[ds.curline as usize];
        let front = &g.sectors[seg.frontsector as usize];
        let back = &g.sectors[seg.backsector as usize];
        let side = &g.sides[seg.sidedef as usize];
        let texnum = g.texturetranslation[side.midtexture as usize];
        let mut lightnum = (front.lightlevel as i32 >> 4) + self.extralight;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let wl = lightnum.clamp(0, 15) as usize;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let mut texturemid = if g.lines[seg.linedef as usize].flags & ML_DONTPEGBOTTOM != 0 {
            let m = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            m.wrapping_add(self.tex[texnum as usize].height).wrapping_sub(self.viewz)
        } else {
            let m = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            m.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let mtc = match ds.maskedtexturecol {
            Clip::Open(b) => b,
            _ => return,
        };
        if !self.tex[texnum as usize].built {
            self.build_texture(g, texnum as usize);
        }
        let t = &self.tex[texnum as usize];
        let (comp_start, comp_end) = (t.comp_start, t.comp_start + t.comp_size);
        for x in x1..=x2 {
            let mi = (mtc + x as isize) as usize;
            if self.openings[mi] != i16::MAX {
                let cmap = if self.fixedcolormap >= 0 {
                    self.fixedcolormap
                } else {
                    let mut index = (spryscale as u32 >> 12) as usize;
                    if index >= 48 {
                        index = 47;
                    }
                    self.scalelight[wl][index]
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / spryscale as u32) as i32;
                let col = self.openings[mi] as i32;
                let t = &self.tex[texnum as usize];
                let c = (col & t.widthmask) as usize;
                let pos = t.colofs[c] as usize;
                let (start, end) = if t.colcomp[c] {
                    if pos == comp_start {
                        (0, 0) // nothing is drawn for the first put-together column
                    } else {
                        (pos - 3, comp_end)
                    }
                } else {
                    (pos - 3, usize::MAX)
                };
                if end > start {
                    let ceil = self.clipval(ds.sprtopclip, x);
                    let floor = self.clipval(ds.sprbottomclip, x);
                    self.draw_masked_column(x, start, end, sprtopscreen, spryscale, iscale, texturemid, cmap, 0, ceil, floor);
                }
                self.openings[mi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_player_sprites(&mut self, g: &G, pnum: usize) {
        let p = &g.players[pnum];
        let mo = &g.mobjs[p.mo as usize];
        let sec = g.subsectors[mo.subsector as usize].sector;
        let lightnum = ((g.sectors[sec as usize].lightlevel as i32 >> 4) + self.extralight).clamp(0, 15);
        let cliptop = [-1i16; SW];
        let clipbot = [self.viewheight as i16; SW];
        for i in 0..2 {
            let psp = p.psprites[i];
            if psp.state == 0 {
                continue;
            }
            let st = &g.t.states[psp.state as usize];
            if st.sprite < 0 || st.sprite as usize >= self.sprites.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", st.sprite));
            }
            let sprdef = &self.sprites[st.sprite as usize];
            let fr = st.frame & FF_FRAMEMASK;
            if fr as usize >= sprdef.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", st.sprite, st.frame));
            }
            let lump = sprdef[fr as usize].lump[0];
            let flip = sprdef[fr as usize].flip[0];
            let l = lump as usize;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(self.spriteoffset[l]);
            let x1 = (self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(self.spritewidth[l]);
            let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let texturemid = (100 << 16) + FRACUNIT / 2 - (psp.sy.wrapping_sub(self.spritetopoffset[l]));
            let vx1 = if x1 < 0 { 0 } else { x1 };
            let vx2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
            let (mut startfrac, xiscale) =
                if flip { (self.spritewidth[l] - 1, self.pspriteiscale.wrapping_neg()) } else { (0, self.pspriteiscale) };
            if vx1 > x1 {
                startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
            }
            let inv = p.powers[crate::defs::PW_INVISIBILITY];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                -1
            } else if self.fixedcolormap >= 0 {
                self.fixedcolormap
            } else if st.frame & FF_FULLBRIGHT != 0 {
                0
            } else {
                self.scalelight[lightnum as usize][47]
            };
            let vis = VisSprite {
                x1: vx1,
                x2: vx2,
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: self.pspritescale << self.detailshift,
                xiscale,
                texturemid,
                patch: lump,
                colormap,
                mobjflags: 0,
            };
            self.draw_vis_sprite(g, &vis, &cliptop, &clipbot);
        }
    }
}

const SIL_BOTH: i32 = 3;
