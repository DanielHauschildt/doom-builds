// r_defs.wgsl — renderer state (chapter 09). Owned by the renderer code.
// RPersist lives in gs (binding 2) and survives frames; RScratch is binding 5 (up to ~24 MB) and is per frame.
struct RPersist {
  fuzzpos: i32,            // step of the shadow pattern, 0..49, never set back (spec 09 §12.1)
  framecount: i32,         // pictures drawn (marks sectors whose objects were looked at)
  own: array<i32, 4094>,
}

const R_MAXDRAWSEGS: i32 = 256;
const R_MAXVISPLANES: i32 = 128;
const R_MAXVIS: i32 = 128;        // vissprites; slots 128/129 hold the weapon and flash
const R_MAXOPENINGS: i32 = 20480;
const R_PBW: i32 = 10;            // words of the per-surface column bitmask (320 bits)

// per-picture constants (written by r_prep, read by the other passes)
struct RFrame {
  on_: i32, player: i32, viewx: i32, viewy: i32, viewz: i32, viewangle: u32, viewsin: i32, viewcos: i32,
  extralight: i32, fixedcm: i32, V: i32, W: i32, H: i32, d: i32, vx: i32, vy: i32,
  centerx: i32, centery: i32, centerxfrac: i32, centeryfrac: i32, clipangle: u32, basexscale: i32, baseyscale: i32,
  pspritescale: i32, pspriteiscale: i32, skytex: i32, skyflat: i32,
  ndrawsegs: i32, nplanes: i32, nvis: i32, ncols: i32, nopen: i32, pad: array<i32, 32>,
}
// a stretch (drawseg)
struct RDseg {
  x1: i32, x2: i32, scale1: i32, scale2: i32, scalestep: i32, sil: i32, bsil: i32, tsil: i32,
  seg: i32, base: i32, topfix: i32, botfix: i32, masked: i32, midtex: i32, toptex: i32, bottex: i32,
  midmid: i32, topmid: i32, botmid: i32, light: i32, maskmid: i32, masklight: i32, relevant: i32, pad: i32,
}
struct RPlane { height: i32, picnum: i32, light: i32, minx: i32, maxx: i32, pad0: i32, pad1: i32, pad2: i32 }
struct RVis {
  x1: i32, x2: i32, gx: i32, gy: i32, gz: i32, gzt: i32, scale: i32, xiscale: i32,
  startfrac: i32, texturemid: i32, pofs: i32, cm: i32, trans: i32, on: i32, pad0: i32, pad1: i32,
}
struct RScratch {
  fr: RFrame,
  vatox: array<i32, 4096>,          // view angle (fine, +90°) -> column
  xtoang: array<u32, 324>,          // column -> angle relative to the view
  distscale: array<i32, 320>,
  yslope: array<i32, 200>,
  ds: array<RDseg, 256>,
  planes: array<RPlane, 128>,
  pbits: array<u32, 1280>,          // per surface: columns that have rows
  ptb: array<u32, 40960>,           // per surface and column: top | bottom << 8
  vis: array<RVis, 130>,
  order: array<i32, 128>,           // vissprites sorted by scale (far first)
  colmask: array<atomic<u32>, 2560>,// per column: bitmask of stretches that matter for objects / walls with holes
  cols: array<vec4<i32>, 81920>,    // per stretch column: rows A, rows B, texture column, clips after
  fcnt: array<i32, 41600>,          // shadow rows per (vissprite slot, column)
  fstart: array<i32, 41600>,        // shadow pattern step at the start of (vissprite slot, column)
  secmark: array<i32, 1024>,        // picture number in which a sector's objects were looked at
}
