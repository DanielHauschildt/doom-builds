// The 3D view (spec 09)
use crate::defs::*;
use crate::fixed::*;
use crate::game::{point_on_node_side, Game};
use crate::wad::{rd16, rd32};
use std::sync::{Arc, OnceLock};

pub const SCREENWIDTH: usize = 320;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const PAD: usize = 1024;
const MAXSHORT: i16 = 0x7fff;

#[derive(Clone, Copy)]
pub struct Ptr(pub *const u8);
unsafe impl Send for Ptr {}
unsafe impl Sync for Ptr {}

/// columns of a texture, built when first needed
pub struct RTex {
    pub cols: Vec<Ptr>,      // first pixel of each column
    pub comp: Vec<bool>,     // column is put together
    pub ends: Vec<Ptr>,      // where reading strips of the column must stop
    pub comp_start: Ptr,
    pub comp_end: Ptr,
    _buf: Box<[u8]>,
}

pub struct TexInfo { pub widthmask: i32, pub height: Fixed }

pub struct SprLump { pub data: Ptr, pub end: Ptr, pub width: Fixed, pub offset: Fixed, pub topoffset: Fixed, pub ncols: i32 }

#[derive(Clone, Copy, Default)]
pub struct SprFrame { pub rotate: bool, pub lump: [i32; 8], pub flip: [bool; 8] }

#[derive(Clone, Copy)]
pub enum Clip { None, ScreenHeight, NegOne, Arr(isize) }

#[derive(Clone, Copy)]
pub struct DrawSeg {
    x1: i32, x2: i32, curline: u32,
    scale1: Fixed, scale2: Fixed, scalestep: Fixed,
    silhouette: i32, bsilheight: Fixed, tsilheight: Fixed,
    sprtopclip: Clip, sprbottomclip: Clip,
    maskedtexturecol: Option<isize>,
}

#[derive(Clone, Copy, Default)]
pub struct VisSprite {
    x1: i32, x2: i32, gx: Fixed, gy: Fixed, gz: Fixed, gzt: Fixed,
    startfrac: Fixed, scale: Fixed, xiscale: Fixed, texturemid: Fixed,
    patch: i32, colormap: i32, // -1 = shadow
    mobjflags: i32,
}

struct Visplane { height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32, top: Vec<u8>, bottom: Vec<u8> }

/// read-only graphics resources, shared by all render threads; lumps are copied/assembled lazily
pub struct Res {
    lumps: Vec<(Ptr, usize)>,
    padded: Vec<OnceLock<Box<[u8]>>>,
    pub colormaps: Vec<u8>,
    pub texinfo: Vec<TexInfo>,
    texdefs: Vec<crate::textures::Texture>,
    textures: Vec<OnceLock<RTex>>,
    patchlumps: Vec<i32>,
    sprlumps: Vec<OnceLock<SprLump>>,
    firstspritelump: i32,
    pub sprites: Vec<Vec<SprFrame>>,
    firstflat: i32,
    translations: [[u8; 256]; 3],
}

pub struct Geom { pub vertexes: Vec<Vertex>, pub segs: Vec<Seg>, pub subsectors: Vec<Subsector>, pub nodes: Vec<Node>, pub lines: Vec<Line> }

#[derive(Clone, Copy, Default)]
pub struct RSector { pub floorheight: Fixed, pub ceilingheight: Fixed, pub floorpic: i32, pub ceilingpic: i32, pub lightlevel: i32, pub thing_start: u32, pub thing_end: u32 }

#[derive(Clone, Copy, Default)]
pub struct RThing { pub x: Fixed, pub y: Fixed, pub z: Fixed, pub angle: u32, pub sprite: i32, pub frame: i32, pub flags: i32 }

#[derive(Clone, Copy, Default)]
pub struct ViewInfo {
    pub x: Fixed, pub y: Fixed, pub z: Fixed, pub angle: u32, pub extralight: i32, pub fixedcolormap: i32,
    pub psp: [Option<(i32, i32, Fixed, Fixed)>; 2], pub invis: i32, pub light: i32,
}

/// everything the 3D view of one picture depends on
pub struct Scene {
    pub geom: Arc<Geom>,
    pub sectors: Vec<RSector>,
    pub things: Vec<RThing>,
    pub sides: Arc<Vec<Side>>,
    pub texturetranslation: Arc<Vec<i32>>,
    pub flattranslation: Arc<Vec<i32>>,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub view: ViewInfo,
    /// current x offsets of scrolling sides (the shared side copy is only renewed for texture changes)
    pub scroll: Vec<(u32, Fixed)>,
}

impl Geom {
    pub fn capture(g: &Game) -> Geom {
        Geom { vertexes: g.vertexes.clone(), segs: g.segs.clone(), subsectors: g.subsectors.clone(), nodes: g.nodes.clone(), lines: g.lines.clone() }
    }
}

/// shared copies of rarely changing game data, renewed when their version changes
pub struct SceneCache { pub sides: Arc<Vec<Side>>, pub tt: Arc<Vec<i32>>, pub ft: Arc<Vec<i32>>, sv: Option<u32>, tv: Option<u32> }
impl SceneCache {
    pub fn new() -> SceneCache { SceneCache { sides: Arc::new(Vec::new()), tt: Arc::new(Vec::new()), ft: Arc::new(Vec::new()), sv: None, tv: None } }
    fn update(&mut self, g: &Game) {
        if self.sv != Some(g.sides_version) { self.sides = Arc::new(g.sides.clone()); self.sv = Some(g.sides_version); }
        if self.tv != Some(g.trans_version) {
            self.tt = Arc::new(g.texturetranslation.clone());
            self.ft = Arc::new(g.flattranslation.clone());
            self.tv = Some(g.trans_version);
        }
    }
}

impl Scene {
    pub fn copy_from(&mut self, o: &Scene) {
        self.sectors.clear(); self.sectors.extend_from_slice(&o.sectors);
        self.things.clear(); self.things.extend_from_slice(&o.things);
        if !Arc::ptr_eq(&self.sides, &o.sides) { self.sides = o.sides.clone(); }
        if !Arc::ptr_eq(&self.texturetranslation, &o.texturetranslation) { self.texturetranslation = o.texturetranslation.clone(); }
        if !Arc::ptr_eq(&self.flattranslation, &o.flattranslation) { self.flattranslation = o.flattranslation.clone(); }
        if !Arc::ptr_eq(&self.geom, &o.geom) { self.geom = o.geom.clone(); }
        self.skytexture = o.skytexture; self.skyflatnum = o.skyflatnum; self.view = o.view;
        self.scroll.clear(); self.scroll.extend_from_slice(&o.scroll);
    }
    pub fn new(geom: Arc<Geom>) -> Scene {
        Scene { geom, sectors: Vec::new(), things: Vec::new(), sides: Arc::new(Vec::new()), texturetranslation: Arc::new(Vec::new()), flattranslation: Arc::new(Vec::new()), skytexture: 0, skyflatnum: 0, view: ViewInfo::default(), scroll: Vec::new() }
    }
    /// fill from the game state (reusing allocations)
    pub fn capture(&mut self, g: &Game, pn: usize, cache: &mut SceneCache) {
        cache.update(g);
        if !Arc::ptr_eq(&self.sides, &cache.sides) { self.sides = cache.sides.clone(); }
        if !Arc::ptr_eq(&self.texturetranslation, &cache.tt) { self.texturetranslation = cache.tt.clone(); self.flattranslation = cache.ft.clone(); }
        self.sectors.clear();
        self.things.clear();
        for sec in &g.sectors[..g.numsectors] {
            let start = self.things.len() as u32;
            let mut t = sec.thinglist;
            while t != NIL {
                let m = &g.mobjs[t as usize];
                self.things.push(RThing { x: m.x, y: m.y, z: m.z, angle: m.angle, sprite: m.sprite, frame: m.frame, flags: m.flags });
                t = m.snext;
            }
            self.sectors.push(RSector { floorheight: sec.floorheight, ceilingheight: sec.ceilingheight, floorpic: sec.floorpic, ceilingpic: sec.ceilingpic,
                lightlevel: sec.lightlevel, thing_start: start, thing_end: self.things.len() as u32 });
        }
        // sectors beyond numsectors (fake sector for missing back sides)
        for sec in &g.sectors[g.numsectors..] {
            let n = self.things.len() as u32;
            self.sectors.push(RSector { floorheight: sec.floorheight, ceilingheight: sec.ceilingheight, floorpic: sec.floorpic, ceilingpic: sec.ceilingpic,
                lightlevel: sec.lightlevel, thing_start: n, thing_end: n });
        }
        self.skytexture = g.skytexture;
        self.skyflatnum = g.skyflatnum;
        self.scroll.clear();
        for &li in &g.linespeciallist {
            let l = &g.lines[li as usize];
            if l.special == 48 && l.sidenum[0] >= 0 {
                let sd = l.sidenum[0] as u32;
                self.scroll.push((sd, g.sides[sd as usize].textureoffset));
            }
        }
        let player = &g.players[pn];
        let mo = &g.mobjs[player.mo as usize];
        let mut psp = [None; 2];
        for i in 0..2 {
            let ps = player.psprites[i];
            if ps.state >= 0 {
                let st = &g.states[ps.state as usize];
                psp[i] = Some((st.sprite, st.frame, ps.sx, ps.sy));
            }
        }
        let sec = g.subsectors[mo.subsector as usize].sector;
        self.view = ViewInfo { x: mo.x, y: mo.y, z: player.viewz, angle: mo.angle, extralight: player.extralight, fixedcolormap: player.fixedcolormap,
            psp, invis: player.powers[PW_INVISIBILITY], light: g.sectors[sec as usize].lightlevel };
    }
}

pub trait Pixel: Copy + Send + 'static {
    fn px(c: u8) -> Self;
    fn val(self) -> Option<u8>;
}
impl Pixel for u8 {
    #[inline(always)] fn px(c: u8) -> u8 { c }
    #[inline(always)] fn val(self) -> Option<u8> { Some(self) }
}
/// worker pixels: bit 8 marks "drawn in this picture"
impl Pixel for u16 {
    #[inline(always)] fn px(c: u8) -> u16 { c as u16 | 0x100 }
    #[inline(always)] fn val(self) -> Option<u8> { if self & 0x100 != 0 { Some(self as u8) } else { None } }
}

/// lets a worker wait until the previous picture is finished: returns the shadow position and the finished screen
pub trait PrevFrame: Send + Sync {
    fn wait(&self, frame: u64) -> (usize, *const u8);
}

/// state needed to finish the masked part of a picture elsewhere
pub struct Resume {
    stage: u8, idx: usize, sprites: Vec<VisSprite>, drawsegs: Vec<DrawSeg>, openings: Vec<i16>,
    view: (Fixed, Fixed, Fixed, u32, i32, i32),
}

/// a column drawing left to the compositor (shadows and what is drawn after them in the same column)
#[derive(Clone, Copy)]
pub struct ColOp { kind: u8, x: i16, yl: i16, yh: i16, src: Ptr, texturemid: Fixed, iscale: Fixed, cmap: u16 }

pub struct Renderer {
    pub record: bool,
    pub dirty: [bool; 320],
    pub ops: Vec<ColOp>,
    pub defer_shadows: bool,
    pub resume: Option<Resume>,
    pub sync: Option<Arc<dyn PrevFrame>>,
    pub frame_no: u64,
    fuzz_started: bool,
    pub fuzz_steps: usize,
    pub prof: [f64; 3],
    prev_screen: *const u8,
    pub res: Arc<Res>,
    // view setup
    pub detailshift: i32,
    pub viewwidth: i32, pub viewheight: i32, pub scaledviewwidth: i32,
    pub viewwindowx: i32, pub viewwindowy: i32,
    centerx: i32, centery: i32, centerxfrac: Fixed, centeryfrac: Fixed, projection: Fixed,
    viewangletox: Vec<i32>, xtoviewangle: Vec<u32>, clipangle: u32,
    scalelight: [[u8; 48]; 16], zlight: [[u8; 128]; 16],
    yslope: Vec<Fixed>, distscale: Vec<Fixed>,
    pspritescale: Fixed, pspriteiscale: Fixed,
    // frame state
    viewx: Fixed, viewy: Fixed, viewz: Fixed, viewangle: u32, viewsin: Fixed, viewcos: Fixed,
    extralight: i32, fixedcolormap: i32, // -1 none
    solidsegs: Vec<(i32, i32)>,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    ceilingclip: Vec<i16>, floorclip: Vec<i16>,
    visplanes: Vec<Visplane>, numvisplanes: usize,
    vissprites: Vec<VisSprite>, numvissprites: usize,
    sector_seen: Vec<u32>, framecount: u32,
    pub fuzzpos: usize,
    spanstart: Vec<i32>,
    // seg state
    frontsector: u32, backsector: u32, curline: u32,
    rw_x: i32, rw_stopx: i32, rw_angle1: u32, rw_normalangle: u32, rw_distance: Fixed,
    rw_scale: Fixed, rw_scalestep: Fixed, rw_offset: Fixed, rw_centerangle: u32,
    walllights: i32, // index into scalelight, or -1 for fixed
    floorplane: usize, ceilingplane: usize, // usize::MAX none
    spritelights: i32,
    sky_texture_mid: Fixed,
}

const FUZZTABLE: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1,
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

impl Res {
    #[inline]
    fn raw(&self, l: usize) -> &[u8] { let (p, n) = self.lumps[l]; unsafe { std::slice::from_raw_parts(p.0, n) } }

    /// lump data followed by zeros
    fn padded(&self, l: usize) -> (*const u8, usize) {
        let b = self.padded[l].get_or_init(|| {
            let d = self.raw(l);
            let mut v = Vec::with_capacity(d.len() + PAD);
            v.extend_from_slice(d);
            v.resize(d.len() + PAD, 0);
            v.into_boxed_slice()
        });
        (b.as_ptr(), b.len())
    }

    pub fn new(g: &Game) -> Res {
        let file = &g.wad;
        let lumps: Vec<(Ptr, usize)> = (0..file.lumps.len()).map(|i| { let d = file.lump(i); (Ptr(d.as_ptr()), d.len()) }).collect();
        let n = lumps.len();
        let mut r = Res {
            lumps, padded: (0..n).map(|_| OnceLock::new()).collect(),
            colormaps: g.wad.lump_by_name("COLORMAP").to_vec(),
            texinfo: Vec::new(), texdefs: g.tex.textures.clone(), textures: Vec::new(), patchlumps: g.tex.patchlumps.clone(),
            sprlumps: Vec::new(), firstspritelump: g.tex.firstspritelump, sprites: Vec::new(), firstflat: g.tex.firstflat, translations: [[0; 256]; 3],
        };
        if r.colormaps.len() < 34 * 256 { r.colormaps.resize(34 * 256, 0); }
        for i in 0..256 {
            for t in 0..3 { r.translations[t][i] = i as u8; }
            if (0x70..=0x7f).contains(&i) {
                r.translations[0][i] = 0x60 + (i as u8 & 0xf);
                r.translations[1][i] = 0x40 + (i as u8 & 0xf);
                r.translations[2][i] = 0x20 + (i as u8 & 0xf);
            }
        }
        for t in &r.texdefs {
            let mut j = 1;
            while j * 2 <= t.width { j <<= 1; }
            r.texinfo.push(TexInfo { widthmask: j - 1, height: t.height << 16 });
        }
        r.textures = (0..r.texdefs.len()).map(|_| OnceLock::new()).collect();
        for t in &r.texdefs {
            for p in &t.patches {
                let ok = p.patch >= 0 && (p.patch as usize) < r.patchlumps.len() && r.patchlumps[p.patch as usize] >= 0;
                if !ok { crate::fatal("R_InitTextures: missing patch in texture"); }
            }
        }
        r.init_sprites(g);
        r
    }

    #[inline]
    pub fn tex(&self, t: usize) -> &RTex { self.textures[t].get_or_init(|| self.build_tex(t)) }

    fn build_tex(&self, t: usize) -> RTex {
        let tex = &self.texdefs[t];
        let width = tex.width.max(0) as usize;
        let mut patchcount = vec![0u8; width];
        let mut collump = vec![-1i32; width];
        let mut colofs = vec![0u16; width];
        for p in &tex.patches {
            let lump = self.patchlumps[p.patch as usize];
            let d = self.raw(lump as usize);
            let x1 = p.originx;
            let x2 = (x1 + rd16(d, 0)).min(width as i32);
            let mut x = x1.max(0);
            while x < x2 {
                patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                collump[x as usize] = lump;
                colofs[x as usize] = (rd32(d, 8 + 4 * (x - x1) as usize).wrapping_add(3)) as u16;
                x += 1;
            }
        }
        let mut compsize: i32 = 0;
        for x in 0..width {
            if patchcount[x] == 0 {
                // no patch: the steps stop here (spec 03 §4.2); this column uses the first put-together column
                collump[x] = -1; colofs[x] = 0;
                break;
            }
            if patchcount[x] > 1 {
                collump[x] = -1;
                colofs[x] = compsize as u16;
                if compsize > 0x10000 - tex.height { crate::fatal("R_GenerateLookup: texture is >64k"); }
                compsize += tex.height;
            }
        }
        let csize = compsize.max(0) as usize;
        let n = (csize + 7) & !7;
        let mut buf = vec![0u8; n + 24 + PAD];
        buf[n..n + 4].copy_from_slice(&((n + 40) as u32).to_le_bytes());
        buf[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
        buf[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
        for p in &tex.patches {
            let lump = self.patchlumps[p.patch as usize];
            let d = self.raw(lump as usize);
            let x1 = p.originx;
            let x2 = (x1 + rd16(d, 0)).min(width as i32);
            let mut x = x1.max(0);
            while x < x2 {
                let xu = x as usize;
                if collump[xu] >= 0 || patchcount[xu] < 2 { x += 1; continue; }
                let mut pc = rd32(d, 8 + 4 * (x - x1) as usize) as usize;
                let cache = colofs[xu] as usize;
                loop {
                    if pc >= d.len() { break; }
                    let top = d[pc];
                    if top == 0xff { break; }
                    let len = if pc + 1 < d.len() { d[pc + 1] as i32 } else { 0 };
                    let mut count = len;
                    let mut position = p.originy + top as i32;
                    if position < 0 { count += position; position = 0; }
                    if position + count > tex.height { count = tex.height - position; }
                    if count > 0 {
                        for k in 0..count as usize {
                            let s = pc + 3 + k;
                            buf[cache + position as usize + k] = if s < d.len() { d[s] } else { 0 };
                        }
                    }
                    pc += len as usize + 4;
                }
                x += 1;
            }
        }
        let buf = buf.into_boxed_slice();
        let base = buf.as_ptr();
        let mut cols = Vec::with_capacity(width.max(1));
        let mut comp = Vec::with_capacity(width.max(1));
        let mut ends = Vec::with_capacity(width.max(1));
        let comp_end = unsafe { base.add(csize) };
        for x in 0..width {
            if collump[x] >= 0 {
                let (lp, len) = self.padded(collump[x] as usize);
                cols.push(Ptr(unsafe { lp.add(colofs[x] as usize) }));
                comp.push(false);
                ends.push(Ptr(unsafe { lp.add(len - 4) }));
            } else {
                cols.push(Ptr(unsafe { base.add(colofs[x] as usize) }));
                comp.push(true);
                ends.push(Ptr(comp_end));
            }
        }
        if width == 0 { cols.push(Ptr(base)); comp.push(true); ends.push(Ptr(comp_end)); }
        RTex { cols, comp, ends, comp_start: Ptr(base), comp_end: Ptr(unsafe { base.add(csize) }), _buf: buf }
    }

    pub fn sprlump(&self, i: usize) -> &SprLump {
        self.sprlumps[i].get_or_init(|| {
            let l = self.firstspritelump as usize + i;
            let (p, len) = self.padded(l);
            let d = self.raw(l);
            let (w, lo, to) = if d.len() >= 8 { (rd16(d, 0), rd16(d, 4), rd16(d, 6)) } else { (0, 0, 0) };
            SprLump { data: Ptr(p), end: Ptr(unsafe { p.add(len - 4) }), width: w << 16, offset: lo << 16, topoffset: to << 16, ncols: w }
        })
    }

    /// 4096 bytes of a flat
    pub fn flat(&self, lump: i32) -> *const u8 {
        if lump < 0 || lump as usize >= self.lumps.len() { return self.padded(self.firstflat as usize).0; }
        let l = lump as usize;
        self.padded(l).0
    }

    fn init_sprites(&mut self, g: &Game) {
        let first = g.tex.firstspritelump;
        let last = g.tex.lastspritelump;
        self.sprlumps = (first..=last).map(|_| OnceLock::new()).collect();
        for name in crate::tables::SPRNAMES.iter() {
            let nb = name.as_bytes();
            let mut frames: Vec<Option<SprFrame>> = vec![None; 29];
            let mut maxframe: i32 = -1;
            let mut install = |frames: &mut Vec<Option<SprFrame>>, lump: i32, frame: i32, rot: i32, flipped: bool| {
                if !(0..29).contains(&frame) || !(0..=8).contains(&rot) { crate::fatal("R_InstallSpriteLump: bad frame characters"); }
                if frame > maxframe { maxframe = frame; }
                let f = frames[frame as usize].get_or_insert(SprFrame { rotate: false, lump: [-1; 8], flip: [false; 8] });
                if rot == 0 {
                    f.rotate = false;
                    for r in 0..8 { f.lump[r] = lump; f.flip[r] = flipped; }
                    return;
                }
                f.rotate = true;
                f.lump[(rot - 1) as usize] = lump;
                f.flip[(rot - 1) as usize] = flipped;
            };
            for l in first..=last {
                let ln = &g.wad.lumps[l as usize].name;
                if &ln[0..4] != nb { continue; }
                let idx = l - first;
                install(&mut frames, idx, ln[4] as i32 - b'A' as i32, ln[5] as i32 - b'0' as i32, false);
                if ln[6] != 0 {
                    install(&mut frames, idx, ln[6] as i32 - b'A' as i32, ln[7] as i32 - b'0' as i32, true);
                }
            }
            let mut out = Vec::new();
            for f in 0..(maxframe + 1) as usize {
                match frames[f] {
                    None => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, (b'A' + f as u8) as char)),
                    Some(fr) => {
                        if fr.rotate && fr.lump.iter().any(|&x| x < 0) { crate::fatal("R_InitSprites: sprite frame is missing rotations"); }
                        out.push(fr);
                    }
                }
            }
            self.sprites.push(out);
        }
    }
}

unsafe impl Send for Renderer {}

impl Renderer {
    pub fn fuzz_used(&self) -> bool { self.fuzz_started }
}

impl Renderer {
    pub fn new(res: Arc<Res>) -> Renderer {
        Renderer {
            record: false, dirty: [false; 320], ops: Vec::new(), defer_shadows: false, resume: None,
            sync: None, frame_no: 0, fuzz_started: false, fuzz_steps: 0, prof: [0.0; 3], prev_screen: std::ptr::null(),
            res,
            detailshift: 0, viewwidth: 0, viewheight: 0, scaledviewwidth: 0, viewwindowx: 0, viewwindowy: 0,
            centerx: 0, centery: 0, centerxfrac: 0, centeryfrac: 0, projection: 0,
            viewangletox: vec![0; 4096], xtoviewangle: vec![0; 321], clipangle: 0,
            scalelight: [[0; 48]; 16], zlight: [[0; 128]; 16], yslope: vec![0; 200], distscale: vec![0; 320],
            pspritescale: 0, pspriteiscale: 0,
            viewx: 0, viewy: 0, viewz: 0, viewangle: 0, viewsin: 0, viewcos: 0, extralight: 0, fixedcolormap: -1,
            solidsegs: Vec::with_capacity(64), drawsegs: Vec::with_capacity(MAXDRAWSEGS), openings: Vec::with_capacity(320 * 64),
            ceilingclip: vec![0; 320], floorclip: vec![0; 320],
            visplanes: Vec::new(), numvisplanes: 0, vissprites: vec![VisSprite::default(); MAXVISSPRITES], numvissprites: 0,
            sector_seen: Vec::new(), framecount: 0, fuzzpos: 0, spanstart: vec![0; 256],
            frontsector: 0, backsector: NIL, curline: 0, rw_x: 0, rw_stopx: 0, rw_angle1: 0, rw_normalangle: 0, rw_distance: 0,
            rw_scale: 0, rw_scalestep: 0, rw_offset: 0, rw_centerangle: 0, walllights: 0, floorplane: usize::MAX, ceilingplane: usize::MAX,
            spritelights: 0, sky_texture_mid: 100 * FRACUNIT,
        }
    }

    /// R_ExecuteSetViewSize
    pub fn set_view_size(&mut self, setblocks: i32, detail: i32) {
        let (sw, vh) = if setblocks == 11 { (320, 200) } else { (setblocks * 32, (setblocks * 168 / 10) & !7) };
        self.scaledviewwidth = sw;
        self.viewheight = vh;
        self.detailshift = detail;
        self.viewwidth = sw >> detail;
        self.centery = vh / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - sw) >> 1;
        self.viewwindowy = if sw == 320 { 0 } else { (168 - vh) >> 1 };
        // texture mapping
        let focallength = fdiv(self.centerxfrac, finetangent(3072));
        let vw = self.viewwidth;
        for i in 0..4096 {
            let ft = finetangent(i);
            let t = if ft > FRACUNIT * 2 { -1 } else if ft < -FRACUNIT * 2 { vw + 1 } else {
                let t = fmul(ft, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
                t.clamp(-1, vw + 1)
            };
            self.viewangletox[i] = t;
        }
        self.xtoviewangle = vec![0; (vw + 1) as usize];
        for x in 0..=vw {
            let mut i = 0;
            while self.viewangletox[i] > x { i += 1; }
            self.xtoviewangle[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 { self.viewangletox[i] = 0; } else if self.viewangletox[i] == vw + 1 { self.viewangletox[i] = vw; }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        self.yslope = vec![0; vh as usize];
        for i in 0..vh {
            let dy = (((i - vh / 2) << 16) + FRACUNIT / 2).abs();
            self.yslope[i as usize] = fdiv(((vw << detail) / 2) * FRACUNIT, dy);
        }
        self.distscale = vec![0; vw as usize];
        for i in 0..vw as usize {
            let cosadj = finecosine((self.xtoviewangle[i] >> 19) as usize).abs();
            self.distscale[i] = fdiv(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let startmap = (15 - i as i32) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / (vw << detail) / 2;
                self.scalelight[i][j as usize] = level.clamp(0, 31) as u8;
            }
            for j in 0..128 {
                let scale = fdiv(160 * FRACUNIT, (j + 1) << 20) >> 12;
                let level = startmap - scale / 2;
                self.zlight[i][j as usize] = level.clamp(0, 31) as u8;
            }
        }
        self.ceilingclip = vec![0; vw as usize];
        self.floorclip = vec![0; vw as usize];
    }

    #[inline(always)]
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> u32 { point_to_angle2(self.viewx, self.viewy, x, y) }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 { return 0; }
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        let t = (fdiv(dy, dx) >> 5) as u32 as usize;
        let angle = (crate::tables::TANTOANGLE[t.min(2048)].wrapping_add(ANG90) >> 19) as usize;
        fdiv(dx, finesine(angle))
    }

    #[inline(always)]
    fn screen_index(&self, x: i32, y: i32) -> usize {
        ((self.viewwindowy + y) as usize) * SCREENWIDTH + (self.viewwindowx + (x << self.detailshift)) as usize
    }

    // ---------------- column drawers ----------------
    #[inline(always)]
    fn draw_column<P: Pixel>(&self, scr: &mut [P], x: i32, yl: i32, yh: i32, src: *const u8, texturemid: Fixed, iscale: Fixed, cmap: usize) {
        let count = yh - yl;
        if count < 0 { return; }
        if yl < 0 || self.viewwindowy + yh >= 200 { crate::fatal("R_DrawColumn: bad range"); }
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
        let dest = self.screen_index(x, yl);
        unsafe {
            let mut d = scr.as_mut_ptr().add(dest);
            let cm = cm.as_ptr();
            if self.detailshift == 0 {
                for _ in 0..=count {
                    *d = P::px(*cm.add(*src.add(((frac >> 16) & 127) as usize) as usize));
                    d = d.add(SCREENWIDTH);
                    frac = frac.wrapping_add(iscale);
                }
            } else {
                for _ in 0..=count {
                    let c = P::px(*cm.add(*src.add(((frac >> 16) & 127) as usize) as usize));
                    *d = c; *d.add(1) = c;
                    d = d.add(SCREENWIDTH);
                    frac = frac.wrapping_add(iscale);
                }
            }
        }
    }

    #[inline(always)]
    fn draw_trans_column<P: Pixel>(&self, scr: &mut [P], x: i32, yl: i32, yh: i32, src: *const u8, texturemid: Fixed, iscale: Fixed, cmap: usize, trans: usize) {
        let count = yh - yl;
        if count < 0 { return; }
        if yl < 0 || self.viewwindowy + yh >= 200 { crate::fatal("R_DrawColumn: bad range"); }
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
        let tr = &self.res.translations[trans];
        let mut dest = self.screen_index(x, yl);
        for _ in 0..=count {
            let idx = (frac >> 16) as isize;
            let p = if (-3..=(PAD as isize / 2)).contains(&idx) { unsafe { *src.offset(idx) } } else { 0 };
            let c = cm[tr[p as usize] as usize];
            scr[dest] = P::px(c);
            if self.detailshift != 0 { scr[dest + 1] = P::px(c); }
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(iscale);
        }
    }

    fn draw_fuzz_column<P: Pixel>(&mut self, scr: &mut [P], x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 { yl = 1; }
        if yh == self.viewheight - 1 { yh = self.viewheight - 2; }
        let count = yh - yl;
        if count < 0 { return; }
        if !self.fuzz_started {
            if let Some(s) = &self.sync {
                let (fp, ptr) = s.wait(self.frame_no);
                self.fuzzpos = fp;
                self.prev_screen = ptr;
            }
            self.fuzz_started = true;
        }
        let mut dest = self.screen_index(x, yl) as isize;
        let w = SCREENWIDTH as isize;
        for _ in 0..=count {
            let off = FUZZTABLE[self.fuzzpos] as isize * w;
            let c = self.fuzz_read(scr, dest + off);
            scr[dest as usize] = P::px(self.res.colormaps[6 * 256 + c as usize]);
            if self.detailshift != 0 {
                let c = self.fuzz_read(scr, dest + 1 + off);
                scr[dest as usize + 1] = P::px(self.res.colormaps[6 * 256 + c as usize]);
            }
            self.fuzzpos += 1;
            if self.fuzzpos == 50 { self.fuzzpos = 0; }
            self.fuzz_steps += 1;
            dest += w;
        }
    }

    #[inline(always)]
    fn fuzz_read<P: Pixel>(&self, scr: &[P], i: isize) -> u8 {
        match scr[i as usize].val() {
            Some(v) => v,
            None => unsafe { *self.prev_screen.add(i as usize) },
        }
    }

    /// R_DrawMaskedColumn. kind: 0 normal, 1 fuzz, 2.. translated (kind-2 = table)
    fn draw_masked_column<P: Pixel>(&mut self, scr: &mut [P], x: i32, col: *const u8, limit: *const u8, texturemid: Fixed, sprtopscreen: Fixed, spryscale: Fixed,
                          iscale: Fixed, cmap: i32, trans: i32, mfloor: i32, mceil: i32) {
        let mut p = col;
        loop {
            if p >= limit { break; }
            let topdelta = unsafe { *p };
            if topdelta == 0xff { break; }
            let length = unsafe { *p.add(1) } as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> 16;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> 16;
            if yh >= mfloor { yh = mfloor - 1; }
            if yl <= mceil { yl = mceil + 1; }
            if yl <= yh {
                let tm = texturemid.wrapping_sub((topdelta as i32) << 16);
                if self.record {
                    if cmap < 0 {
                        self.dirty[x as usize] = true;
                        self.ops.push(ColOp { kind: 0, x: x as i16, yl: yl as i16, yh: yh as i16, src: Ptr(std::ptr::null()), texturemid: 0, iscale: 0, cmap: 0 });
                        p = unsafe { p.add(length as usize + 4) };
                        continue;
                    }
                    if self.dirty[x as usize] {
                        let kind = if trans >= 0 { 2 + trans as u8 } else { 1 };
                        self.ops.push(ColOp { kind, x: x as i16, yl: yl as i16, yh: yh as i16, src: Ptr(unsafe { p.add(3) }), texturemid: tm, iscale, cmap: cmap as u16 });
                        p = unsafe { p.add(length as usize + 4) };
                        continue;
                    }
                }
                if cmap < 0 {
                    self.draw_fuzz_column(scr, x, yl, yh);
                } else if trans >= 0 {
                    self.draw_trans_column(scr, x, yl, yh, unsafe { p.add(3) }, tm, iscale, cmap as usize, trans as usize);
                } else {
                    self.draw_column(scr, x, yl, yh, unsafe { p.add(3) }, tm, iscale, cmap as usize);
                }
            }
            p = unsafe { p.add(length as usize + 4) };
        }
    }

    // ---------------- frame ----------------
    pub fn render_player_view<P: Pixel>(&mut self, g: &Scene, scr: &mut [P]) {
        let v = g.view;
        self.viewx = v.x;
        self.viewy = v.y;
        self.viewangle = v.angle;
        self.extralight = v.extralight;
        self.viewz = v.z;
        self.viewsin = finesine((self.viewangle >> 19) as usize);
        self.viewcos = finecosine((self.viewangle >> 19) as usize);
        self.fixedcolormap = if v.fixedcolormap != 0 { v.fixedcolormap } else { -1 };
        self.framecount = self.framecount.wrapping_add(1);
        self.fuzz_started = false;
        self.fuzz_steps = 0;
        self.resume = None;
        if self.record { self.dirty = [false; 320]; self.ops.clear(); }
        if self.sector_seen.len() < g.sectors.len() { self.sector_seen = vec![0; g.sectors.len()]; }
        // clear clipsegs
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fffffff, -1));
        self.solidsegs.push((self.viewwidth, 0x7fffffff));
        self.drawsegs.clear();
        // clear planes
        for i in 0..self.viewwidth as usize { self.floorclip[i] = self.viewheight as i16; self.ceilingclip[i] = -1; }
        self.numvisplanes = 0;
        self.openings.clear();
        self.numvissprites = 0;
        // bsp
        let t0 = std::time::Instant::now();
        if g.geom.nodes.is_empty() { self.subsector(g, scr, 0); } else { self.render_bsp_node(g, scr, (g.geom.nodes.len() - 1) as u32); }
        let t1 = std::time::Instant::now();
        self.draw_planes(g, scr);
        let t2 = std::time::Instant::now();
        self.draw_masked(g, scr);
        let t3 = std::time::Instant::now();
        self.prof[0] += (t1 - t0).as_secs_f64();
        self.prof[1] += (t2 - t1).as_secs_f64();
        self.prof[2] += (t3 - t2).as_secs_f64();
    }

    fn render_bsp_node<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], bspnum: u32) {
        if bspnum & NF_SUBSECTOR != 0 {
            self.subsector(g, scr, (bspnum & !NF_SUBSECTOR) as usize);
            return;
        }
        let node = &g.geom.nodes[bspnum as usize];
        let side = point_on_node_side(self.viewx, self.viewy, node);
        let c0 = node.children[side];
        let c1 = node.children[side ^ 1];
        let bbox = node.bbox[side ^ 1];
        self.render_bsp_node(g, scr, c0);
        if self.check_bbox(&bbox) { self.render_bsp_node(g, scr, c1); }
    }

    fn check_bbox(&self, bsp: &[Fixed; 4]) -> bool {
        const CHECKCOORD: [[usize; 4]; 12] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0], [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0, 0, 0, 0], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0, 0, 0, 0]];
        let boxx = if self.viewx <= bsp[BOXLEFT] { 0 } else if self.viewx < bsp[BOXRIGHT] { 1 } else { 2 };
        let boxy = if self.viewy >= bsp[BOXTOP] { 0 } else if self.viewy > bsp[BOXBOTTOM] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let cc = CHECKCOORD[boxpos];
        let x1 = bsp[cc[0]]; let y1 = bsp[cc[1]]; let x2 = bsp[cc[2]]; let y2 = bsp[cc[3]];
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span { return false; }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span { return false; }
            angle2 = ca.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> 19) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> 19) as usize;
        let sx1 = self.viewangletox[a1];
        let mut sx2 = self.viewangletox[a2];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut i = 0;
        while self.solidsegs[i].1 < sx2 { i += 1; }
        if sx1 >= self.solidsegs[i].0 && sx2 <= self.solidsegs[i].1 { return false; }
        true
    }

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32, skyflatnum: i32) -> usize {
        if picnum == skyflatnum { height = 0; lightlevel = 0; }
        for i in 0..self.numvisplanes {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel { return i; }
        }
        self.new_plane(height, picnum, lightlevel)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32) -> usize {
        if self.numvisplanes == 128 { crate::fatal("R_FindPlane: no more visplanes"); }
        let w = self.viewwidth as usize + 2;
        if self.numvisplanes == self.visplanes.len() {
            self.visplanes.push(Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: vec![0xff; w.max(322)], bottom: vec![0; w.max(322)] });
        }
        let i = self.numvisplanes;
        self.numvisplanes += 1;
        let p = &mut self.visplanes[i];
        p.height = height; p.picnum = picnum; p.lightlevel = lightlevel;
        p.minx = SCREENWIDTH as i32; p.maxx = -1;
        for v in p.top.iter_mut() { *v = 0xff; }
        i
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff { break; }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.visplanes[pl];
            p.minx = unionl; p.maxx = unionh;
            return pl;
        }
        let (h, pic, ll) = (p.height, p.picnum, p.lightlevel);
        let n = self.new_plane(h, pic, ll);
        let p = &mut self.visplanes[n];
        p.minx = start; p.maxx = stop;
        n
    }

    fn subsector<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], num: usize) {
        let sub = &g.geom.subsectors[num];
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &g.sectors[fs as usize];
        self.floorplane = if sec.floorheight < self.viewz { self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel, g.skyflatnum) } else { usize::MAX };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.skyflatnum {
            self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel, g.skyflatnum)
        } else { usize::MAX };
        self.add_sprites(g, fs);
        let first = sub.firstline as usize;
        for i in 0..sub.numlines.max(0) as usize {
            self.add_line(g, scr, (first + i) as u32);
        }
    }

    fn add_line<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], line: u32) {
        self.curline = line;
        let seg = &g.geom.segs[line as usize];
        let v1 = &g.geom.vertexes[seg.v1 as usize];
        let v2 = &g.geom.vertexes[seg.v2 as usize];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return; }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span { return; }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span { return; }
            angle2 = ca.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize];
        if x1 == x2 { return; }
        self.backsector = seg.backsector;
        let fs = &g.sectors[self.frontsector as usize];
        if seg.backsector == NIL {
            self.clip_solid(g, scr, x1, x2 - 1);
            return;
        }
        let bs = &g.sectors[seg.backsector as usize];
        if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
            self.clip_solid(g, scr, x1, x2 - 1);
            return;
        }
        if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
            self.clip_pass(g, scr, x1, x2 - 1);
            return;
        }
        if bs.ceilingpic == fs.ceilingpic && bs.floorpic == fs.floorpic && bs.lightlevel == fs.lightlevel && g.sides[seg.sidedef as usize].midtexture == 0 {
            return;
        }
        self.clip_pass(g, scr, x1, x2 - 1);
    }

    fn clip_solid<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, first, last);
                self.solidsegs.insert(start, (first, last));
                return;
            }
            let sf = self.solidsegs[start].0;
            self.store_wall_range(g, scr, first, sf - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 { return; }
        let mut next = start;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let a = self.solidsegs[next].1 + 1;
            let b = self.solidsegs[next + 1].0 - 1;
            self.store_wall_range(g, scr, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                if next != start { self.solidsegs.drain(start + 1..=next); }
                return;
            }
        }
        let a = self.solidsegs[next].1 + 1;
        self.store_wall_range(g, scr, a, last);
        self.solidsegs[start].1 = last;
        if next != start { self.solidsegs.drain(start + 1..=next); }
    }

    fn clip_pass<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, first, last);
                return;
            }
            let sf = self.solidsegs[start].0;
            self.store_wall_range(g, scr, first, sf - 1);
        }
        if last <= self.solidsegs[start].1 { return; }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let a = self.solidsegs[start].1 + 1;
            let b = self.solidsegs[start + 1].0 - 1;
            self.store_wall_range(g, scr, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 { return; }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, scr, a, last);
    }

    fn scale_from_global_angle(&self, visangle: u32) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle));
        let sinea = finesine((anglea >> 19) as usize);
        let sineb = finesine((angleb >> 19) as usize);
        let num = fmul(self.projection, sineb) << self.detailshift;
        let den = fmul(self.rw_distance, sinea);
        if den > num >> 16 {
            let s = fdiv(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else { 64 * FRACUNIT }
    }

    #[inline(always)]
    fn get_column(&self, tex: i32, col: i32) -> *const u8 {
        let t = self.res.tex(tex as usize);
        let c = (col & self.res.texinfo[tex as usize].widthmask) as usize;
        t.cols[c.min(t.cols.len() - 1)].0
    }

    fn store_wall_range<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS { return; }
        let seg = &g.geom.segs[self.curline as usize];
        let side = &g.sides[seg.sidedef as usize];
        let line = &g.geom.lines[seg.linedef as usize];
        let fs = &g.sectors[self.frontsector as usize];
        let v1 = &g.geom.vertexes[seg.v1 as usize];
        let v2 = &g.geom.vertexes[seg.v2 as usize];
        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine((distangle >> 19) as usize);
        self.rw_distance = fmul(hyp, sineval);
        let mut ds = DrawSeg {
            x1: start, x2: stop, curline: self.curline, scale1: 0, scale2: 0, scalestep: 0, silhouette: 0, bsilheight: 0, tsilheight: 0,
            sprtopclip: Clip::None, sprbottomclip: Clip::None, maskedtexturecol: None,
        };
        self.rw_x = start;
        self.rw_stopx = stop + 1;
        self.rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        ds.scale1 = self.rw_scale;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            self.rw_scalestep = ds.scale2.wrapping_sub(self.rw_scale) / (stop - start);
            ds.scalestep = self.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
            // rw_scalestep keeps its previous value (unused for a single column)
        }
        let mut worldtop = fs.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = fs.floorheight.wrapping_sub(self.viewz);
        let mut midtexture = 0; let mut toptexture = 0; let mut bottomtexture = 0; let mut maskedtexture = false;
        let mut rw_midtexturemid = 0; let mut rw_toptexturemid = 0; let mut rw_bottomtexturemid = 0;
        let mut markfloor; let mut markceiling;
        let mut worldhigh = 0; let mut worldlow = 0;
        let bsn = self.backsector;
        let mut maskedcol_base: isize = 0;
        if bsn == NIL {
            midtexture = g.texturetranslation[side.midtexture as usize];
            markfloor = true; markceiling = true;
            if line.flags & ML_DONTPEGBOTTOM != 0 {
                let vtop = fs.floorheight.wrapping_add(self.res.texinfo[side.midtexture as usize].height);
                rw_midtexturemid = vtop.wrapping_sub(self.viewz);
            } else {
                rw_midtexturemid = worldtop;
            }
            rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
            ds.silhouette = SIL_BOTH;
            ds.sprtopclip = Clip::ScreenHeight;
            ds.sprbottomclip = Clip::NegOne;
            ds.bsilheight = i32::MAX;
            ds.tsilheight = i32::MIN;
        } else {
            let bs = &g.sectors[bsn as usize];
            ds.silhouette = 0;
            if fs.floorheight > bs.floorheight { ds.silhouette = SIL_BOTTOM; ds.bsilheight = fs.floorheight; }
            else if bs.floorheight > self.viewz { ds.silhouette = SIL_BOTTOM; ds.bsilheight = i32::MAX; }
            if fs.ceilingheight < bs.ceilingheight { ds.silhouette |= SIL_TOP; ds.tsilheight = fs.ceilingheight; }
            else if bs.ceilingheight < self.viewz { ds.silhouette |= SIL_TOP; ds.tsilheight = i32::MIN; }
            if bs.ceilingheight <= fs.floorheight { ds.sprbottomclip = Clip::NegOne; ds.bsilheight = i32::MAX; ds.silhouette |= SIL_BOTTOM; }
            if bs.floorheight >= fs.ceilingheight { ds.sprtopclip = Clip::ScreenHeight; ds.tsilheight = i32::MIN; ds.silhouette |= SIL_TOP; }
            worldhigh = bs.ceilingheight.wrapping_sub(self.viewz);
            worldlow = bs.floorheight.wrapping_sub(self.viewz);
            if fs.ceilingpic == g.skyflatnum && bs.ceilingpic == g.skyflatnum { worldtop = worldhigh; }
            markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
            markceiling = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
            if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight { markceiling = true; markfloor = true; }
            if worldhigh < worldtop {
                toptexture = g.texturetranslation[side.toptexture as usize];
                if line.flags & ML_DONTPEGTOP != 0 { rw_toptexturemid = worldtop; } else {
                    let vtop = bs.ceilingheight.wrapping_add(self.res.texinfo[side.toptexture as usize].height);
                    rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                }
            }
            if worldlow > worldbottom {
                bottomtexture = g.texturetranslation[side.bottomtexture as usize];
                if line.flags & ML_DONTPEGBOTTOM != 0 { rw_bottomtexturemid = worldtop; } else { rw_bottomtexturemid = worldlow; }
            }
            rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
            rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
            if side.midtexture != 0 {
                maskedtexture = true;
                maskedcol_base = self.openings.len() as isize - self.rw_x as isize;
                ds.maskedtexturecol = Some(maskedcol_base);
                let n = (self.rw_stopx - self.rw_x) as usize;
                self.openings.resize(self.openings.len() + n, 0);
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        if segtextured {
            let mut offsetangle = self.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            let sineval = finesine((offsetangle >> 19) as usize);
            self.rw_offset = fmul(hyp, sineval);
            if self.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 { self.rw_offset = self.rw_offset.wrapping_neg(); }
            let mut xoff = side.textureoffset;
            if !g.scroll.is_empty() {
                if let Some(&(_, o)) = g.scroll.iter().find(|&&(sd, _)| sd == seg.sidedef) { xoff = o; }
            }
            self.rw_offset = self.rw_offset.wrapping_add(xoff).wrapping_add(seg.offset);
            self.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            if self.fixedcolormap < 0 {
                let mut lightnum = (fs.lightlevel >> 4) + self.extralight;
                if v1.y == v2.y { lightnum -= 1; } else if v1.x == v2.x { lightnum += 1; }
                self.walllights = lightnum.clamp(0, 15);
            }
        }
        if fs.floorheight >= self.viewz { markfloor = false; }
        if fs.ceilingheight <= self.viewz && fs.ceilingpic != g.skyflatnum { markceiling = false; }
        worldtop >>= 4;
        worldbottom >>= 4;
        let cyf4 = self.centeryfrac >> 4;
        let topstep = fmul(self.rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = cyf4.wrapping_sub(fmul(worldtop, self.rw_scale));
        let bottomstep = fmul(self.rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = cyf4.wrapping_sub(fmul(worldbottom, self.rw_scale));
        let mut pixhigh = 0; let mut pixhighstep = 0; let mut pixlow = 0; let mut pixlowstep = 0;
        if bsn != NIL {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = cyf4.wrapping_sub(fmul(worldhigh, self.rw_scale));
                pixhighstep = fmul(self.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = cyf4.wrapping_sub(fmul(worldlow, self.rw_scale));
                pixlowstep = fmul(self.rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling { self.ceilingplane = self.check_plane(self.ceilingplane, self.rw_x, self.rw_stopx - 1); }
        if markfloor { self.floorplane = self.check_plane(self.floorplane, self.rw_x, self.rw_stopx - 1); }

        // R_RenderSegLoop
        let fixed = self.fixedcolormap;
        while self.rw_x < self.rw_stopx {
            let x = self.rw_x as usize;
            let mut yl = (topfrac.wrapping_add(4095)) >> 12;
            if yl < self.ceilingclip[x] as i32 + 1 { yl = self.ceilingclip[x] as i32 + 1; }
            if markceiling {
                let top = self.ceilingclip[x] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[x] as i32 { bottom = self.floorclip[x] as i32 - 1; }
                if top <= bottom {
                    let p = &mut self.visplanes[self.ceilingplane];
                    p.top[x + 1] = top as u8; p.bottom[x + 1] = bottom as u8;
                }
            }
            let mut yh = bottomfrac >> 12;
            if yh >= self.floorclip[x] as i32 { yh = self.floorclip[x] as i32 - 1; }
            if markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[x] as i32 - 1;
                if top <= self.ceilingclip[x] as i32 { top = self.ceilingclip[x] as i32 + 1; }
                if top <= bottom {
                    let p = &mut self.visplanes[self.floorplane];
                    p.top[x + 1] = top as u8; p.bottom[x + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0usize;
            let mut iscale = 0;
            if segtextured {
                let angle = (self.rw_centerangle.wrapping_add(self.xtoviewangle[x]) >> 19) as usize;
                texturecolumn = self.rw_offset.wrapping_sub(fmul(finetangent(angle), self.rw_distance)) >> 16;
                let index = ((self.rw_scale as u32) >> 12).min(47) as usize;
                cmap = if fixed >= 0 { fixed as usize } else { self.scalelight[self.walllights as usize][index] as usize };
                iscale = (0xffff_ffffu32 / (self.rw_scale as u32)) as i32;
            }
            if midtexture != 0 {
                let src = self.get_column(midtexture, texturecolumn);
                self.draw_column(scr, self.rw_x, yl, yh, src, rw_midtexturemid, iscale, cmap);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> 12;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[x] as i32 { mid = self.floorclip[x] as i32 - 1; }
                    if mid >= yl {
                        let src = self.get_column(toptexture, texturecolumn);
                        self.draw_column(scr, self.rw_x, yl, mid, src, rw_toptexturemid, iscale, cmap);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(4095)) >> 12;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= self.ceilingclip[x] as i32 { mid = self.ceilingclip[x] as i32 + 1; }
                    if mid <= yh {
                        let src = self.get_column(bottomtexture, texturecolumn);
                        self.draw_column(scr, self.rw_x, mid, yh, src, rw_bottomtexturemid, iscale, cmap);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(maskedcol_base + x as isize) as usize] = texturecolumn as i16;
                }
            }
            self.rw_scale = self.rw_scale.wrapping_add(self.rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
            self.rw_x += 1;
        }

        let n = (self.rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && matches!(ds.sprtopclip, Clip::None) {
            let base = self.openings.len();
            self.openings.extend_from_slice(&self.ceilingclip[start as usize..start as usize + n]);
            ds.sprtopclip = Clip::Arr(base as isize - start as isize);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && matches!(ds.sprbottomclip, Clip::None) {
            let base = self.openings.len();
            self.openings.extend_from_slice(&self.floorclip[start as usize..start as usize + n]);
            ds.sprbottomclip = Clip::Arr(base as isize - start as isize);
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 { ds.silhouette |= SIL_TOP; ds.tsilheight = i32::MIN; }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 { ds.silhouette |= SIL_BOTTOM; ds.bsilheight = i32::MAX; }
        self.drawsegs.push(ds);
    }

    // ---------------- planes ----------------
    fn draw_planes<P: Pixel>(&mut self, g: &Scene, scr: &mut [P]) {
        let basea = (self.viewangle.wrapping_sub(ANG90) >> 19) as usize;
        let basexscale = fdiv(finecosine(basea), self.centerxfrac);
        let baseyscale = fdiv(finesine(basea), self.centerxfrac).wrapping_neg();
        for pi in 0..self.numvisplanes {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.visplanes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx { continue; }
            if picnum == g.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                for x in minx..=maxx {
                    let (yl, yh) = { let p = &self.visplanes[pi]; (p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32) };
                    if yl <= yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22) as i32;
                        let src = self.get_column(g.skytexture, angle);
                        self.draw_column(scr, x, yl, yh, src, self.sky_texture_mid, iscale, 0);
                    }
                }
                continue;
            }
            let flat = g.flattranslation.get(picnum as usize).copied().unwrap_or(picnum);
            let src = self.res.flat(self.res.firstflat + flat);
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            {
                let p = &mut self.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            let mut x = minx;
            while x <= stop {
                let (t1, b1, t2, b2) = {
                    let p = &self.visplanes[pi];
                    (p.top[x as usize] as i32, p.bottom[x as usize] as i32, p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32)
                };
                self.make_spans(scr, x, t1, b1, t2, b2, planeheight, light, src, basexscale, baseyscale);
                x += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn make_spans<P: Pixel>(&mut self, scr: &mut [P], x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, ph: Fixed, light: usize, src: *const u8, bxs: Fixed, bys: Fixed) {
        while t1 < t2 && t1 <= b1 {
            let s = self.spanstart[t1 as usize];
            self.map_plane(scr, t1, s, x - 1, ph, light, src, bxs, bys);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.spanstart[b1 as usize];
            self.map_plane(scr, b1, s, x - 1, ph, light, src, bxs, bys);
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 { self.spanstart[t2 as usize] = x; t2 += 1; }
        while b2 > b1 && b2 >= t2 { self.spanstart[b2 as usize] = x; b2 -= 1; }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane<P: Pixel>(&self, scr: &mut [P], y: i32, x1: i32, x2: i32, ph: Fixed, light: usize, src: *const u8, bxs: Fixed, bys: Fixed) {
        let distance = fmul(ph, self.yslope[y as usize]);
        let xstep = fmul(distance, bxs);
        let ystep = fmul(distance, bys);
        let length = fmul(distance, self.distscale[x1 as usize]);
        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> 19) as usize;
        let xfrac = self.viewx.wrapping_add(fmul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fmul(finesine(angle), length));
        let cmap = if self.fixedcolormap >= 0 { self.fixedcolormap as usize } else {
            let index = ((distance as u32) >> 20).min(127) as usize;
            self.zlight[light][index] as usize
        };
        let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
        let mut position: u32 = (((xfrac as u32) << 10) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0xffff);
        let step: u32 = (((xstep as u32) << 10) & 0xffff_0000) | (((ystep >> 6) as u32) & 0xffff);
        let dest = self.screen_index(x1, y);
        if x2 < x1 { return; }
        unsafe {
            let cm = cm.as_ptr();
            let mut d = scr.as_mut_ptr().add(dest);
            if self.detailshift == 0 {
                for _ in x1..=x2 {
                    let spot = (((position >> 4) & 0x0fc0) | (position >> 26)) as usize;
                    *d = P::px(*cm.add(*src.add(spot) as usize));
                    d = d.add(1);
                    position = position.wrapping_add(step);
                }
            } else {
                for _ in x1..=x2 {
                    let spot = (((position >> 4) & 0x0fc0) | (position >> 26)) as usize;
                    let c = P::px(*cm.add(*src.add(spot) as usize));
                    *d = c; *d.add(1) = c;
                    d = d.add(2);
                    position = position.wrapping_add(step);
                }
            }
        }
    }

    // ---------------- sprites ----------------
    fn add_sprites(&mut self, g: &Scene, sec: u32) {
        if self.sector_seen[sec as usize] == self.framecount { return; }
        self.sector_seen[sec as usize] = self.framecount;
        let s = &g.sectors[sec as usize];
        self.spritelights = ((s.lightlevel >> 4) + self.extralight).clamp(0, 15);
        for t in s.thing_start..s.thing_end {
            self.project_sprite(g, t);
        }
    }

    fn project_sprite(&mut self, g: &Scene, t: u32) {
        let th = &g.things[t as usize];
        let tr_x = th.x.wrapping_sub(self.viewx);
        let tr_y = th.y.wrapping_sub(self.viewy);
        let gxt = fmul(tr_x, self.viewcos);
        let gyt = fmul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT { return; }
        let xscale = fdiv(self.projection, tz);
        let gxt = fmul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fmul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) { return; }
        if th.sprite < 0 || th.sprite as usize >= self.res.sprites.len() { crate::fatal("R_ProjectSprite: invalid sprite number"); }
        let sprdef = &self.res.sprites[th.sprite as usize];
        let fr = (th.frame & 0x7fff) as usize;
        if fr >= sprdef.len() { crate::fatal("R_ProjectSprite: invalid sprite frame"); }
        let sprframe = sprdef[fr];
        let (lump, flip) = if sprframe.rotate {
            let ang = self.point_to_angle(th.x, th.y);
            let rot = (ang.wrapping_sub(th.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else { (sprframe.lump[0], sprframe.flip[0]) };
        let sl = self.res.sprlump(lump as usize);
        tx = tx.wrapping_sub(sl.offset);
        let x1 = (self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> 16;
        if x1 > self.viewwidth { return; }
        tx = tx.wrapping_add(sl.width);
        let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> 16) - 1;
        if x2 < 0 { return; }
        if self.numvissprites == MAXVISSPRITES { return; }
        let mut vis = VisSprite::default();
        vis.mobjflags = th.flags;
        vis.scale = xscale << self.detailshift;
        vis.gx = th.x; vis.gy = th.y; vis.gz = th.z;
        vis.gzt = th.z.wrapping_add(sl.topoffset);
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = if x1 < 0 { 0 } else { x1 };
        vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fdiv(FRACUNIT, xscale);
        if flip { vis.startfrac = sl.width - 1; vis.xiscale = iscale.wrapping_neg(); } else { vis.startfrac = 0; vis.xiscale = iscale; }
        if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
        vis.patch = lump;
        vis.colormap = if th.flags & MF_SHADOW != 0 { -1 } else if self.fixedcolormap >= 0 { self.fixedcolormap } else if th.frame & 0x8000 != 0 { 0 } else {
            let index = (xscale >> (12 - self.detailshift)).min(47).max(0) as usize;
            self.scalelight[self.spritelights as usize][index] as i32
        };
        self.vissprites[self.numvissprites] = vis;
        self.numvissprites += 1;
    }

    fn draw_vis_sprite<P: Pixel>(&mut self, scr: &mut [P], vis: &VisSprite, clipbot: &[i16], cliptop: &[i16]) {
        let trans = if vis.colormap >= 0 && vis.mobjflags & MF_TRANSLATION != 0 { ((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) - 1 } else { -1 };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let texturemid = vis.texturemid;
        let mut frac = vis.startfrac;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(texturemid, spryscale));
        let sl = self.res.sprlump(vis.patch as usize);
        let (base, end, ncols) = (sl.data.0, sl.end.0, sl.ncols);
        let mut x = vis.x1;
        while x <= vis.x2 {
            let texturecolumn = frac >> 16;
            if texturecolumn < 0 || texturecolumn >= ncols { crate::fatal("R_DrawSpriteRange: bad texturecolumn"); }
            let co = unsafe { (base.add(8 + 4 * texturecolumn as usize) as *const i32).read_unaligned() };
            let col = base.wrapping_offset(co as isize);
            self.draw_masked_column(scr, x, col, end, texturemid, sprtopscreen, spryscale, iscale, vis.colormap, trans,
                                    clipbot[x as usize] as i32, cliptop[x as usize] as i32);
            x += 1;
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    #[inline(always)]
    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => 0,
            Clip::ScreenHeight => self.viewheight as i16,
            Clip::NegOne => -1,
            Clip::Arr(b) => self.openings[(b + x as isize) as usize],
        }
    }

    fn point_on_seg_side(&self, g: &Scene, x: Fixed, y: Fixed, segi: u32) -> bool {
        let seg = &g.geom.segs[segi as usize];
        let v1 = &g.geom.vertexes[seg.v1 as usize];
        let v2 = &g.geom.vertexes[seg.v2 as usize];
        let node = Node { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y), bbox: [[0; 4]; 2], children: [0; 2] };
        point_on_node_side(x, y, &node) == 1
    }

    #[inline(never)]
    fn draw_sprite<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], spr: &VisSprite) {
        let mut clipbot = [0i16; 320];
        let mut cliptop = [0i16; 320];
        for x in spr.x1..=spr.x2 { clipbot[x as usize] = -2; cliptop[x as usize] = -2; }
        let mut i = self.drawsegs.len();
        while i > 0 {
            i -= 1;
            let ds = self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) { continue; }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && !self.point_on_seg_side(g, spr.gx, spr.gy, ds.curline)) {
                if ds.maskedtexturecol.is_some() { self.render_masked_seg_range(g, scr, i, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            if sil & SIL_BOTTOM != 0 {
                for x in r1..=r2 { if clipbot[x as usize] == -2 { clipbot[x as usize] = self.clip_value(ds.sprbottomclip, x); } }
            }
            if sil & SIL_TOP != 0 {
                for x in r1..=r2 { if cliptop[x as usize] == -2 { cliptop[x as usize] = self.clip_value(ds.sprtopclip, x); } }
            }
        }
        for x in spr.x1..=spr.x2 {
            if clipbot[x as usize] == -2 { clipbot[x as usize] = self.viewheight as i16; }
            if cliptop[x as usize] == -2 { cliptop[x as usize] = -1; }
        }
        self.draw_vis_sprite(scr, spr, &clipbot, &cliptop);
    }

    fn render_masked_seg_range<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], dsi: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[dsi];
        let seg = &g.geom.segs[ds.curline as usize];
        let fs = &g.sectors[seg.frontsector as usize];
        let bs = &g.sectors[seg.backsector as usize];
        let side = &g.sides[seg.sidedef as usize];
        let line = &g.geom.lines[seg.linedef as usize];
        let texnum = g.texturetranslation[side.midtexture as usize];
        let v1 = &g.geom.vertexes[seg.v1 as usize];
        let v2 = &g.geom.vertexes[seg.v2 as usize];
        let mut lightnum = (fs.lightlevel >> 4) + self.extralight;
        if v1.y == v2.y { lightnum -= 1; } else if v1.x == v2.x { lightnum += 1; }
        let walllights = lightnum.clamp(0, 15) as usize;
        let mcol = ds.maskedtexturecol.unwrap();
        let scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(scalestep));
        let mut texturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            let t = if fs.floorheight > bs.floorheight { fs.floorheight } else { bs.floorheight };
            t.wrapping_add(self.res.texinfo[texnum as usize].height).wrapping_sub(self.viewz)
        } else {
            let t = if fs.ceilingheight < bs.ceilingheight { fs.ceilingheight } else { bs.ceilingheight };
            t.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let res = self.res.clone();
        let t = res.tex(texnum as usize);
        let widthmask = res.texinfo[texnum as usize].widthmask;
        for x in x1..=x2 {
            let idx = (mcol + x as isize) as usize;
            let mc = self.openings[idx];
            if mc != MAXSHORT {
                let cmap = if self.fixedcolormap >= 0 { self.fixedcolormap } else {
                    let index = ((spryscale as u32) >> 12).min(47) as usize;
                    self.scalelight[walllights][index] as i32
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32)) as i32;
                let c = (mc as i32 & widthmask) as usize;
                let c = c.min(t.cols.len() - 1);
                let colstart = t.cols[c].0;
                let iscomp = t.comp[c];
                let end = t.ends[c].0;
                let mfloor = self.clip_value(ds.sprbottomclip, x) as i32;
                let mceil = self.clip_value(ds.sprtopclip, x) as i32;
                if !(iscomp && colstart == t.comp_start.0) {
                    self.draw_masked_column(scr, x, colstart.wrapping_sub(3), end, texturemid, sprtopscreen, spryscale, iscale, cmap, -1, mfloor, mceil);
                }
                self.openings[idx] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(scalestep);
        }
    }

    fn draw_masked<P: Pixel>(&mut self, g: &Scene, scr: &mut [P]) {
        // stable sort by scale, smallest first
        let n = self.numvissprites;
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        let sorted: Vec<VisSprite> = order.iter().map(|&i| self.vissprites[i]).collect();
        self.masked_from(g, scr, sorted, 0);
    }

    fn masked_from<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], sorted: Vec<VisSprite>, start: usize) {
        for k in start..sorted.len() {
            let spr = sorted[k];
            self.draw_sprite(g, scr, &spr);
        }
        let mut i = self.drawsegs.len();
        while i > 0 {
            i -= 1;
            if self.drawsegs[i].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                self.render_masked_seg_range(g, scr, i, x1, x2);
            }
        }
        self.draw_player_sprites(g, scr);
    }

    fn save_resume(&mut self, stage: u8, idx: usize, sprites: Vec<VisSprite>) {
        self.resume = Some(Resume {
            stage, idx, sprites, drawsegs: self.drawsegs.clone(), openings: self.openings.clone(),
            view: (self.viewx, self.viewy, self.viewz, self.viewangle, self.extralight, self.fixedcolormap),
        });
    }

    /// replay column drawings left by a worker, in order, onto the real screen
    pub fn replay<P: Pixel>(&mut self, scr: &mut [P], ops: &[ColOp]) {
        for o in ops {
            let (x, yl, yh) = (o.x as i32, o.yl as i32, o.yh as i32);
            match o.kind {
                0 => self.draw_fuzz_column(scr, x, yl, yh),
                1 => self.draw_column(scr, x, yl, yh, o.src.0, o.texturemid, o.iscale, o.cmap as usize),
                k => self.draw_trans_column(scr, x, yl, yh, o.src.0, o.texturemid, o.iscale, o.cmap as usize, (k - 2) as usize),
            }
        }
    }

    /// finish a picture whose shadow drawing was left to the compositor
    pub fn resume<P: Pixel>(&mut self, g: &Scene, scr: &mut [P], r: Resume) {
        (self.viewx, self.viewy, self.viewz, self.viewangle, self.extralight, self.fixedcolormap) = r.view;
        self.drawsegs = r.drawsegs;
        self.openings = r.openings;
        if r.stage == 0 {
            self.masked_from(g, scr, r.sprites, r.idx);
        } else {
            self.draw_player_sprites(g, scr);
        }
    }

    fn draw_player_sprites<P: Pixel>(&mut self, g: &Scene, scr: &mut [P]) {
        let lightnum = ((g.view.light >> 4) + self.extralight).clamp(0, 15) as usize;
        let clipbot = [self.viewheight as i16; 320];
        let cliptop = [-1i16; 320];
        for i in 0..2 {
            let Some((sprite, frame, sx, sy)) = g.view.psp[i] else { continue };
            if sprite < 0 || sprite as usize >= self.res.sprites.len() { crate::fatal("R_ProjectSprite: invalid sprite number"); }
            let sprdef = &self.res.sprites[sprite as usize];
            let fr = (frame & 0x7fff) as usize;
            if fr >= sprdef.len() { crate::fatal("R_ProjectSprite: invalid sprite frame"); }
            let lump = sprdef[fr].lump[0];
            let flip = sprdef[fr].flip[0];
            let sl = self.res.sprlump(lump as usize);
            let mut tx = sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(sl.offset);
            let x1 = (self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> 16;
            if x1 > self.viewwidth { continue; }
            tx = tx.wrapping_add(sl.width);
            let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> 16) - 1;
            if x2 < 0 { continue; }
            let mut vis = VisSprite::default();
            vis.mobjflags = 0;
            vis.texturemid = (100 << 16) + FRACUNIT / 2 - sy.wrapping_sub(sl.topoffset);
            vis.x1 = if x1 < 0 { 0 } else { x1 };
            vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
            vis.scale = self.pspritescale << self.detailshift;
            if flip { vis.xiscale = self.pspriteiscale.wrapping_neg(); vis.startfrac = sl.width - 1; } else { vis.xiscale = self.pspriteiscale; vis.startfrac = 0; }
            if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
            vis.patch = lump;
            let inv = g.view.invis;
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 { -1 } else if self.fixedcolormap >= 0 { self.fixedcolormap } else if frame & 0x8000 != 0 { 0 } else {
                self.scalelight[lightnum][47] as i32
            };
            self.draw_vis_sprite(scr, &vis, &clipbot, &cliptop);
        }
    }
}

const SIL_BOTH: i32 = 3;

impl Renderer {
    pub fn debug_checks(&self) {
        let f = fdiv(self.centerxfrac, finetangent(3072));
        eprintln!("W={} f={} A0={:#x} Ac={:#x} Alast={:#x} X2048={} c={}", self.viewwidth, f, self.xtoviewangle[0], self.xtoviewangle[self.centerx as usize], self.xtoviewangle[(self.viewwidth - 1) as usize], self.viewangletox[2048], self.centerx);
        let q = 10;
        eprintln!("floor q10: {:?}", [0, 4, 9, 19, 39, 127].iter().map(|&j| self.zlight[q][j]).collect::<Vec<_>>());
        eprintln!("floor q8 j9: {}  wall q10 j0,47: {} {}", self.zlight[8][9], self.scalelight[10][0], self.scalelight[10][47]);
    }
}
