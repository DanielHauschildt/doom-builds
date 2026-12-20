// r_main.c -- the 3D picture of chapter 09 (C reference model, testbench only).  GPLv2.
//
// Hardware shape: everything below that is not in XM is a fixed-size array (a BRAM in the circuit):
// view tables, clip arrays, solidsegs, drawsegs, openings, visplanes, vissprites, colormaps copy.
// The BSP walk uses an explicit stack.  No allocation in the frame loop.
//
// REGISTERS:
//   viewwidth, scaledviewwidth, viewheight, viewwindowx, viewwindowy, detailshift, centerx, centery,
//   centerxfrac, centeryfrac, projection, pspritescale, pspriteiscale, clipangle, basexscale, baseyscale,
//   setblocks, setdetail, setsizeneeded,
//   viewx, viewy, viewz, viewangle, viewsin, viewcos, extralight, fixedcmap, viewplayer, framecount,
//   fuzzpos (persistent, ch09 §12.1), newend (solidsegs count), ds_n (drawsegs), lastvisplane,
//   lastopening, num_vissprites, and the per-wall registers rw_* / seg_* of R_StoreWallRange.
#include "game.h"

#define SW 320
#define SH 200
#define MAXDRAWSEGS   256      // ch09 §15
#define MAXVISSPRITES 128
#define MAXVISPLANES  128
#define MAXOPENINGS   (SW * 64) // 20480, ch09 §15
#define MAXSOLID      (32 + 256 + 8)   // ch09 §15: fatal above 32 is checked per subsector
#define LIGHTLEVELS   16
#define MAXLIGHTSCALE 48
#define MAXLIGHTZ     128
#define NUMCOLORMAPS  32
#define MINZ          (4 * FRACUNIT)
#define BSPSTACK      4096
#define SIL_BOTTOM    1
#define SIL_TOP       2
#define ML_DONTPEGTOP    8
#define ML_DONTPEGBOTTOM 16
#define ML_MAPPED        256
#define NOCLIP        INT32_MIN   // "no clip array" (NULL in the original)

static inline int32_t ADD(int32_t a, int32_t b) { return (int32_t)((uint32_t)a + (uint32_t)b); }
static inline int32_t SUB(int32_t a, int32_t b) { return (int32_t)((uint32_t)a - (uint32_t)b); }
static inline int32_t MUL(int32_t a, int32_t b) { return (int32_t)((uint32_t)a * (uint32_t)b); }
static inline int32_t ABS(int32_t a) { return a < 0 ? (int32_t)(0u - (uint32_t)a) : a; }

uint8_t screen[64000];
static uint8_t backscreen[64000];              // border pattern (screens[1] of the original)
static uint8_t colormaps[34][256];             // copy of COLORMAP (BRAM)
static uint8_t translationtables[3][256];      // ch09 §12.2

// ---------------- view size (ch09 §2) ----------------
int viewwidth, scaledviewwidth, viewheight, viewwindowx, viewwindowy, detailshift;
int setblocks = 9, setdetail = 0, setsizeneeded;
static int centerx, centery;
static fixed_t centerxfrac, centeryfrac, projection, pspritescale, pspriteiscale;
static int viewangletox[4096];                 // X(i), ch09 §3.1
static angle_t xtoviewangle[SW + 1];           // A(x)
static angle_t clipangle;                      // E
static fixed_t yslope[SH], distscale[SW];
static uint8_t scalelight[LIGHTLEVELS][MAXLIGHTSCALE];   // light table numbers (ch09 §4)
static uint8_t zlight[LIGHTLEVELS][MAXLIGHTZ];

// ---------------- per picture ----------------
static fixed_t viewx, viewy, viewz, viewsin, viewcos;
static angle_t viewangle;
static int extralight, fixedcmap;              // fixedcmap 0 = none, else light table 1 or 32
static int32_t viewplayer;
static int framecount;
int fuzzpos;

// clip memory: one BRAM of int16. [0,SW) = "screenheightarray" (H), [SW,2SW) = "negonearray" (-1),
// openings from 2*SW on.  Clip arrays are stored as a base index b, element x at clipmem[b + x].
// The openings part is larger than MAXOPENINGS so that an overflow is caught after all walls (§15).
#define SCREENHEIGHTARRAY 0
#define NEGONEARRAY       SW
#define SPRCLIP_TOP       (2 * SW)          // clip limits of the object being drawn (§9.2)
#define SPRCLIP_BOT       (3 * SW)
#define OPENINGS0         (4 * SW)
#define CLIPMEM_SIZE      (OPENINGS0 + MAXDRAWSEGS * 3 * SW + SW)
static int16_t clipmem[CLIPMEM_SIZE];
static int lastopening;                        // index into clipmem
static int16_t floorclip[SW], ceilingclip[SW]; // L and U of ch09 §5.4 (signed 16-bit, wrap)

typedef struct { int first, last; } cliprange_t;
static cliprange_t solidsegs[MAXSOLID];
static int newend;

typedef struct {
    int32_t curline;
    int x1, x2;
    fixed_t scale1, scale2, scalestep;
    int silhouette;
    fixed_t bsilheight, tsilheight;
    int sprtopclip, sprbottomclip, maskedtexturecol;   // clipmem base indices or NOCLIP
} drawseg_t;
static drawseg_t drawsegs[MAXDRAWSEGS];
static int ds_n;

typedef struct {
    fixed_t height;
    int picnum, lightlevel, minx, maxx;
    uint8_t top[SW + 2], bottom[SW + 2];       // index x+1; 0xff = empty (bytes as in the original)
} visplane_t;
static visplane_t visplanes[MAXVISPLANES];
static int lastvisplane;
static int floorplane, ceilingplane;           // index or -1

typedef struct {
    int x1, x2;
    fixed_t gx, gy, gz, gzt, startfrac, scale, xiscale, texturemid;
    int patch;                                 // absolute lump
    int colormap;                              // light table, -1 = shadow
    int32_t mobjflags;
} vissprite_t;
static vissprite_t vissprites[MAXVISSPRITES + 1];   // last one = overflow sprite (never drawn)
static int num_vissprites;
static int vsorted[MAXVISSPRITES];

// ======================================================================= tables
static int clampi(int v, int lo, int hi) { return v < lo ? lo : v > hi ? hi : v; }

// ch09 §3.1 columns and angles
static void init_texture_mapping(void) {
    fixed_t focallength = FixedDiv(centerxfrac, finetangent(3072));
    for (int i = 0; i < 4096; i++) {
        int t;
        if (finetangent(i) > FRACUNIT * 2) t = -1;
        else if (finetangent(i) < -FRACUNIT * 2) t = viewwidth + 1;
        else {
            t = FixedMul(finetangent(i), focallength);
            t = (int32_t)(ADD(SUB(centerxfrac, t), FRACUNIT - 1)) >> FRACBITS;
            if (t < -1) t = -1; else if (t > viewwidth + 1) t = viewwidth + 1;
        }
        viewangletox[i] = t;
    }
    for (int x = 0; x <= viewwidth; x++) {
        int i = 0;
        while (viewangletox[i] > x) i++;
        xtoviewangle[x] = ((angle_t)i << ANGLETOFINESHIFT) - ANG90;
    }
    for (int i = 0; i < 4096; i++) {
        if (viewangletox[i] == -1) viewangletox[i] = 0;
        else if (viewangletox[i] == viewwidth + 1) viewangletox[i] = viewwidth;
    }
    clipangle = xtoviewangle[0];
}

// ch09 §4 floor light tables (zlight)
static void init_light_tables(void) {
    for (int i = 0; i < LIGHTLEVELS; i++) {
        int startmap = ((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS;   // 60 - 4q
        for (int j = 0; j < MAXLIGHTZ; j++) {
            int scale = FixedDiv(SW / 2 * FRACUNIT, (j + 1) << 20) >> 12;   // 160/(j+1)
            int level = startmap - scale / 2;                                 // 80/(j+1)
            zlight[i][j] = clampi(level, 0, NUMCOLORMAPS - 1);
        }
    }
}

void R_SetViewSize(int blocks, int detail) { setsizeneeded = 1; setblocks = blocks; setdetail = detail; }

void R_ExecuteSetViewSize(void) {
    setsizeneeded = 0;
    if (setblocks == 11) { scaledviewwidth = SW; viewheight = SH; }   // ch09 §2
    else { scaledviewwidth = setblocks * 32; viewheight = (setblocks * 168 / 10) & ~7; }
    detailshift = setdetail;
    viewwidth = scaledviewwidth >> detailshift;
    centery = viewheight / 2; centerx = viewwidth / 2;
    centerxfrac = centerx << FRACBITS; centeryfrac = centery << FRACBITS;
    projection = centerxfrac;
    viewwindowx = (SW - scaledviewwidth) / 2;
    viewwindowy = scaledviewwidth == SW ? 0 : (168 - viewheight) / 2;
    init_texture_mapping();
    pspritescale = FRACUNIT * viewwidth / SW;          // ch09 §11
    pspriteiscale = FRACUNIT * SW / viewwidth;
    for (int i = 0; i < SW; i++) { clipmem[SCREENHEIGHTARRAY + i] = viewheight; clipmem[NEGONEARRAY + i] = -1; }
    for (int i = 0; i < viewheight; i++) {             // ch09 §6.2 distance factor per row
        fixed_t dy = MUL(i - viewheight / 2, FRACUNIT) + FRACUNIT / 2;
        dy = ABS(dy);
        yslope[i] = FixedDiv((viewwidth << detailshift) / 2 * FRACUNIT, dy);
    }
    for (int i = 0; i < viewwidth; i++) {
        fixed_t cosadj = ABS(finecosine(xtoviewangle[i] >> ANGLETOFINESHIFT));
        distscale[i] = FixedDiv(FRACUNIT, cosadj);
    }
    for (int i = 0; i < LIGHTLEVELS; i++) {            // ch09 §4 walls and objects
        int startmap = ((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS;
        for (int j = 0; j < MAXLIGHTSCALE; j++) {
            int level = startmap - j * SW / (viewwidth << detailshift) / 2;
            scalelight[i][j] = clampi(level, 0, NUMCOLORMAPS - 1);
        }
    }
}

void R_Init(void) {
    for (int i = 0; i < 34 * 256; i++) colormaps[i >> 8][i & 255] = RB(colormaps_ba + i);
    for (int i = 0; i < 256; i++) {                    // ch09 §12.2
        if (i >= 0x70 && i <= 0x7f) {
            translationtables[0][i] = 0x60 + (i & 0xf);
            translationtables[1][i] = 0x40 + (i & 0xf);
            translationtables[2][i] = 0x20 + (i & 0xf);
        } else translationtables[0][i] = translationtables[1][i] = translationtables[2][i] = i;
    }
    init_light_tables();
    R_SetViewSize(setblocks, setdetail);
    R_ExecuteSetViewSize();
}

// ======================================================================= column / span drawers
// byte of a texture/picture source; at and after `end` the original shows unrelated memory: 0 (ch09 §7)
static inline uint8_t srcbyte(uint32_t ba, uint32_t end) { return ba < end ? RB(ba) : 0; }

typedef struct {
    int x, yl, yh;
    int cmap;                 // light table number
    uint32_t src, srcend;     // byte address of pixel 0, end of readable data
    fixed_t iscale, texturemid;
    int translate;            // 0 none, 1..3 player colors (no remainder by 128, ch09 §12.2)
} dc_t;
static dc_t dc;

// ch09 §5.5 / §8.3 column: pixel = (frac >> 16) mod 128 (or without the remainder when translated)
static void draw_column(void) {
    int count = dc.yh - dc.yl;
    if (count < 0) return;
    if ((unsigned)dc.x >= SW || dc.yl < 0 || dc.yh >= SH)          // ch09 §15 drawing outside the screen
        I_Error("R_DrawColumn: %d to %d at %d", dc.yl, dc.yh, dc.x);
    const uint8_t *cm = colormaps[dc.cmap];
    const uint8_t *tr = dc.translate ? translationtables[dc.translate - 1] : 0;
    fixed_t frac = ADD(dc.texturemid, MUL(dc.yl - centery, dc.iscale));
    int sx = viewwindowx + (dc.x << detailshift);
    uint8_t *dest = &screen[(viewwindowy + dc.yl) * SW + sx];
    for (int y = dc.yl; y <= dc.yh; y++) {
        uint8_t c;
        if (tr) c = cm[tr[srcbyte(dc.src + (uint32_t)(frac >> FRACBITS), dc.srcend)]];
        else c = cm[srcbyte(dc.src + ((frac >> FRACBITS) & 127), dc.srcend)];
        dest[0] = c;
        if (detailshift) dest[1] = c;                  // low detail: one view column = 2 screen columns
        dest += SW;
        frac = ADD(frac, dc.iscale);
    }
}

// ch09 §12.1 shadow: 50-step pattern, + = row below
static const int8_t fuzzoffset[50] = {
    1,-1,1,-1,1,1,-1,1,1,-1,  1,1,1,-1,1,1,1,-1,-1,-1,  -1,1,-1,-1,1,1,1,1,-1,1,
    -1,1,1,-1,-1,1,1,-1,-1,-1, -1,1,1,1,1,-1,1,1,-1,1 };
static void draw_fuzz_column(void) {
    if (!dc.yl) dc.yl = 1;
    if (dc.yh == viewheight - 1) dc.yh = viewheight - 2;
    int count = dc.yh - dc.yl;
    if (count < 0) return;                             // a strip without visible row uses no step
    if ((unsigned)dc.x >= SW || dc.yl < 0 || dc.yh >= SH)
        I_Error("R_DrawFuzzColumn: %d to %d at %d", dc.yl, dc.yh, dc.x);
    int sx = viewwindowx + (dc.x << detailshift);
    int p = (viewwindowy + dc.yl) * SW + sx;
    for (int y = dc.yl; y <= dc.yh; y++) {
        int off = fuzzoffset[fuzzpos] * SW;
        screen[p] = colormaps[6][screen[p + off]];
        if (detailshift) screen[p + 1] = colormaps[6][screen[p + 1 + off]];   // 13 #17: both pixels
        if (++fuzzpos == 50) fuzzpos = 0;
        p += SW;
    }
}

// ch09 §6.2 span
static struct { int y, x1, x2, cmap; uint32_t src, srcend; fixed_t xfrac, yfrac, xstep, ystep; } ds;
static void draw_span(void) {
    uint32_t position = (((uint32_t)ds.xfrac << 10) & 0xffff0000u) | (((uint32_t)ds.yfrac >> 6) & 0xffff);
    uint32_t step = (((uint32_t)ds.xstep << 10) & 0xffff0000u) | (((uint32_t)ds.ystep >> 6) & 0xffff);
    // (uint32)>>6 then &0xffff == floor(b/64) mod 65536 for negative b too
    const uint8_t *cm = colormaps[ds.cmap];
    uint8_t *dest = &screen[(viewwindowy + ds.y) * SW + viewwindowx + (ds.x1 << detailshift)];
    for (int x = ds.x1; x <= ds.x2; x++) {
        uint32_t spot = ((position >> 4) & 0x0fc0) | (position >> 26);
        uint8_t c = cm[srcbyte(ds.src + spot, ds.srcend)];
        *dest++ = c;
        if (detailshift) *dest++ = c;
        position += step;
    }
}

// ======================================================================= helpers
static int sector_light(int32_t sec) {               // light step q (ch09 §4) without wall correction
    return (G(sec, SEC_LIGHT) >> 4) + extralight;
}
static int texcol_entry(int tex, int col, uint32_t *w1) {   // returns word 0 of the TEXCOL entry
    col &= G(TX(tex), TX_WIDTHMASK);                  // ch09 §7: remainder by the texture width
    uint32_t a = F(TX(tex), TX_COLS) + 2 * col;
    *w1 = M[a + 1];
    return (int)M[a];
}
// R_GetColumn: byte address of pixel 0 of a texture column (+ end of readable data)
static uint32_t get_column(int tex, int col, uint32_t *end) {
    uint32_t w0 = (uint32_t)texcol_entry(tex, col, end);
    if (w0 & 0x80000000u) return w0 & 0x7fffffffu;
    return w0 + 3;
}

// ch05 §1.3 side test (the subsector test) for a line given by start and lengths
static int point_on_side(fixed_t x, fixed_t y, fixed_t lx, fixed_t ly, fixed_t ldx, fixed_t ldy) {
    if (!ldx) { if (x <= lx) return ldy > 0; return ldy < 0; }
    if (!ldy) { if (y <= ly) return ldx < 0; return ldx > 0; }
    fixed_t dx = SUB(x, lx), dy = SUB(y, ly);
    if ((ldy ^ ldx ^ dx ^ dy) & 0x80000000) return ((ldy ^ dx) & 0x80000000) ? 1 : 0;
    fixed_t left = FixedMul(ldy >> FRACBITS, dx);
    fixed_t right = FixedMul(dy, ldx >> FRACBITS);
    return right < left ? 0 : 1;
}
static int point_on_seg_side(fixed_t x, fixed_t y, int32_t seg) {   // ch09 §5.6
    fixed_t lx = G(seg, SG_V1X), ly = G(seg, SG_V1Y);
    return point_on_side(x, y, lx, ly, SUB(G(seg, SG_V2X), lx), SUB(G(seg, SG_V2Y), ly));
}
static angle_t point_to_angle(fixed_t x, fixed_t y) { return R_PointToAngle2(viewx, viewy, x, y); }

// ch02 §7 distance for drawing walls
static fixed_t point_to_dist(fixed_t x, fixed_t y) {
    fixed_t dx = ABS(SUB(x, viewx)), dy = ABS(SUB(y, viewy));
    if (dy > dx) { fixed_t t = dx; dx = dy; dy = t; }
    if (!dx && !dy) return 0;
    int idx = FixedDiv(dy, dx) >> 5;
    if (idx < 0 || idx > 2048) idx = idx < 0 ? 0 : 2048;   // only reachable with sizes of 32768 units
    angle_t angle = (tantoangle[idx] + ANG90) >> ANGLETOFINESHIFT;
    return FixedDiv(dx, finesine(angle));
}

// ======================================================================= planes (ch09 §6)
static fixed_t basexscale, baseyscale;
static void clear_planes(void) {
    for (int i = 0; i < viewwidth; i++) { floorclip[i] = viewheight; ceilingclip[i] = -1; }
    lastvisplane = 0;
    lastopening = OPENINGS0;
    angle_t angle = (viewangle - ANG90) >> ANGLETOFINESHIFT;
    basexscale = FixedDiv(finecosine(angle), centerxfrac);
    baseyscale = -FixedDiv(finesine(angle), centerxfrac);
}

static int new_plane(fixed_t height, int picnum, int light) {
    if (lastvisplane == MAXVISPLANES) I_Error("R_FindPlane: no more visplanes");   // ch09 §15
    visplane_t *p = &visplanes[lastvisplane];
    p->height = height; p->picnum = picnum; p->lightlevel = light;
    p->minx = SW; p->maxx = -1;
    memset(p->top, 0xff, sizeof p->top);
    return lastvisplane++;
}

// ch09 §6.1 subsector: first surface with the same height, flat and light; sky ignores both
static int find_plane(fixed_t height, int picnum, int light) {
    if (picnum == skyflatnum) { height = 0; light = 0; }
    for (int i = 0; i < lastvisplane; i++)
        if (visplanes[i].height == height && visplanes[i].picnum == picnum && visplanes[i].lightlevel == light)
            return i;
    return new_plane(height, picnum, light);
}

// ch09 §6.1 stretch: new surface if the old one has rows in any column of the stretch
static int check_plane(int pi, int start, int stop) {
    visplane_t *pl = &visplanes[pi];
    int intrl, intrh, unionl, unionh, x;
    if (start < pl->minx) { intrl = pl->minx; unionl = start; } else { unionl = pl->minx; intrl = start; }
    if (stop > pl->maxx) { intrh = pl->maxx; unionh = stop; } else { unionh = pl->maxx; intrh = stop; }
    for (x = intrl; x <= intrh; x++) if (pl->top[x + 1] != 0xff) break;
    if (x > intrh) { pl->minx = unionl; pl->maxx = unionh; return pi; }
    int ni = new_plane(pl->height, pl->picnum, pl->lightlevel);
    visplanes[ni].minx = start; visplanes[ni].maxx = stop;
    return ni;
}

static int spanstart[SH];
static fixed_t planeheight;
static int planezlight;            // row of zlight
static void map_plane(int y, int x1, int x2) {
    fixed_t distance = FixedMul(planeheight, yslope[y]);
    ds.xstep = FixedMul(distance, basexscale);
    ds.ystep = FixedMul(distance, baseyscale);
    fixed_t length = FixedMul(distance, distscale[x1]);
    angle_t angle = (viewangle + xtoviewangle[x1]) >> ANGLETOFINESHIFT;
    ds.xfrac = ADD(viewx, FixedMul(finecosine(angle), length));
    ds.yfrac = SUB(-(uint32_t)viewy, FixedMul(finesine(angle), length));
    if (fixedcmap) ds.cmap = fixedcmap;
    else {
        uint32_t index = (uint32_t)distance >> 20;    // distance counts as unsigned (ch09 §4)
        if (index >= MAXLIGHTZ) index = MAXLIGHTZ - 1;
        ds.cmap = zlight[planezlight][index];
    }
    ds.y = y; ds.x1 = x1; ds.x2 = x2;
    draw_span();
}

static void make_spans(int x, int t1, int b1, int t2, int b2) {
    while (t1 < t2 && t1 <= b1) { map_plane(t1, spanstart[t1], x - 1); t1++; }
    while (b1 > b2 && b1 >= t1) { map_plane(b1, spanstart[b1], x - 1); b1--; }
    while (t2 < t1 && t2 <= b2) { spanstart[t2] = x; t2++; }
    while (b2 > b1 && b2 >= t2) { spanstart[b2] = x; b2--; }
}

static void draw_planes(void) {
    // ch09 §15: remembered columns are checked after all walls, before the surfaces
    if (lastopening - OPENINGS0 > MAXOPENINGS) I_Error("R_DrawPlanes: opening overflow (%d)", lastopening - OPENINGS0);
    for (int i = 0; i < lastvisplane; i++) {
        visplane_t *pl = &visplanes[i];
        if (pl->minx > pl->maxx) continue;
        if (pl->picnum == skyflatnum) {                 // ch09 §6.3 sky
            dc.iscale = pspriteiscale >> detailshift;
            dc.cmap = 0;                                // always light table 0 (kept mistake)
            dc.texturemid = 100 * FRACUNIT;
            dc.translate = 0;
            for (int x = pl->minx; x <= pl->maxx; x++) {
                dc.yl = pl->top[x + 1]; dc.yh = pl->bottom[x + 1];
                if (dc.yl <= dc.yh) {
                    int angle = (viewangle + xtoviewangle[x]) >> 22;
                    dc.x = x;
                    dc.src = get_column(sky_texture, angle, &dc.srcend);   // not translated
                    draw_column();
                }
            }
            continue;
        }
        int flat = pl->picnum;                          // animated flat (08 §11.1)
        int shown = (flat >= 0 && flat < 1024) ? G(FLATTRANS_BASE, flat) : flat;
        int lump = (shown >= 0 && shown < 1024) ? G(FLATLUMP_BASE, shown) : firstflat + shown;
        ds.src = W_LumpPos(lump);
        ds.srcend = ds.src + (uint32_t)W_LumpLen(lump);
        planeheight = ABS(SUB(pl->height, viewz));
        planezlight = clampi((pl->lightlevel >> 4) + extralight, 0, LIGHTLEVELS - 1);
        pl->top[pl->maxx + 2] = 0xff;
        pl->top[pl->minx] = 0xff;
        int stop = pl->maxx + 1;
        for (int x = pl->minx; x <= stop; x++)
            make_spans(x, pl->top[x], pl->bottom[x], pl->top[x + 1], pl->bottom[x + 1]);
    }
}

// ======================================================================= walls (ch09 §5)
static int32_t frontsector, backsector, curline, sidedef, linedef;
static angle_t rw_angle1, rw_normalangle, rw_centerangle;
static fixed_t rw_distance, rw_offset, rw_scale, rw_scalestep;
static int rw_x, rw_stopx;
static fixed_t rw_midtexturemid, rw_toptexturemid, rw_bottomtexturemid;
static int midtexture, toptexture, bottomtexture, maskedtexture, segtextured, markfloor, markceiling;
static int maskedtexturecol;     // clipmem base
static fixed_t topfrac, topstep, bottomfrac, bottomstep, pixhigh, pixhighstep, pixlow, pixlowstep;
static int walllight;            // row of scalelight

// ch09 §5.2 true scale
static fixed_t scale_from_global_angle(angle_t visangle) {
    angle_t anglea = ANG90 + (visangle - viewangle);
    angle_t angleb = ANG90 + (visangle - rw_normalangle);
    fixed_t sinea = finesine(anglea >> ANGLETOFINESHIFT);   // 13 #30: angles unsigned
    fixed_t sineb = finesine(angleb >> ANGLETOFINESHIFT);
    fixed_t num = MUL(FixedMul(projection, sineb), 1 << detailshift);
    fixed_t den = FixedMul(rw_distance, sinea);
    fixed_t scale;
    if (den > num >> 16) {
        scale = FixedDiv(num, den);
        if (scale > 64 * FRACUNIT) scale = 64 * FRACUNIT;
        else if (scale < 256) scale = 256;
    } else scale = 64 * FRACUNIT;
    return scale;
}

static int wall_cmap(fixed_t scale) {                 // ch09 §4, scale unsigned
    if (fixedcmap) return fixedcmap;
    uint32_t index = (uint32_t)scale >> 12;
    if (index >= MAXLIGHTSCALE) index = MAXLIGHTSCALE - 1;
    return scalelight[walllight][index];
}

// ch09 §5.4 "In each column"
static void render_seg_loop(void) {
    int texturecolumn = 0;
    for (; rw_x < rw_stopx; rw_x++) {
        int yl = ADD(topfrac, 4095) >> 12;              // first row below the front ceiling
        if (yl < ceilingclip[rw_x] + 1) yl = ceilingclip[rw_x] + 1;
        if (markceiling) {
            int top = ceilingclip[rw_x] + 1, bottom = yl - 1;
            if (bottom >= floorclip[rw_x]) bottom = floorclip[rw_x] - 1;
            if (top <= bottom) { visplanes[ceilingplane].top[rw_x + 1] = top; visplanes[ceilingplane].bottom[rw_x + 1] = bottom; }
        }
        int yh = bottomfrac >> 12;                      // last row above the front floor
        if (yh >= floorclip[rw_x]) yh = floorclip[rw_x] - 1;
        if (markfloor) {
            int top = yh + 1, bottom = floorclip[rw_x] - 1;
            if (top <= ceilingclip[rw_x]) top = ceilingclip[rw_x] + 1;
            if (top <= bottom) { visplanes[floorplane].top[rw_x + 1] = top; visplanes[floorplane].bottom[rw_x + 1] = bottom; }
        }
        if (segtextured) {                              // ch09 §5.5 texture column
            angle_t angle = (rw_centerangle + xtoviewangle[rw_x]) >> ANGLETOFINESHIFT;
            texturecolumn = SUB(rw_offset, FixedMul(finetangent(angle), rw_distance)) >> FRACBITS;  // may read past
            dc.cmap = wall_cmap(rw_scale);
            dc.x = rw_x;
            dc.iscale = rw_scale ? (int32_t)(0xffffffffu / (uint32_t)rw_scale) : -1;
            dc.translate = 0;
        }
        if (midtexture) {                               // solid piece
            dc.yl = yl; dc.yh = yh;
            dc.texturemid = rw_midtexturemid;
            dc.src = get_column(midtexture, texturecolumn, &dc.srcend);
            draw_column();
            ceilingclip[rw_x] = viewheight;
            floorclip[rw_x] = -1;
        } else {
            if (toptexture) {
                int mid = pixhigh >> 12;
                pixhigh = ADD(pixhigh, pixhighstep);
                if (mid >= floorclip[rw_x]) mid = floorclip[rw_x] - 1;
                if (mid >= yl) {
                    dc.yl = yl; dc.yh = mid;
                    dc.texturemid = rw_toptexturemid;
                    dc.src = get_column(toptexture, texturecolumn, &dc.srcend);
                    draw_column();
                    ceilingclip[rw_x] = mid;
                } else ceilingclip[rw_x] = yl - 1;
            } else if (markceiling) ceilingclip[rw_x] = yl - 1;
            if (bottomtexture) {
                int mid = ADD(pixlow, 4095) >> 12;
                pixlow = ADD(pixlow, pixlowstep);
                if (mid <= ceilingclip[rw_x]) mid = ceilingclip[rw_x] + 1;
                if (mid <= yh) {
                    dc.yl = mid; dc.yh = yh;
                    dc.texturemid = rw_bottomtexturemid;
                    dc.src = get_column(bottomtexture, texturecolumn, &dc.srcend);
                    draw_column();
                    floorclip[rw_x] = mid;
                } else floorclip[rw_x] = yh + 1;
            } else if (markfloor) floorclip[rw_x] = yh + 1;
            if (maskedtexture) clipmem[maskedtexturecol + rw_x] = (int16_t)texturecolumn;   // low 16 bits
        }
        rw_scale = ADD(rw_scale, rw_scalestep);
        topfrac = ADD(topfrac, topstep);
        bottomfrac = ADD(bottomfrac, bottomstep);
    }
}

static int textrans(int tex) { return (tex >= 0 && tex < 2048) ? G(TEXTRANS_BASE, tex) : tex; }

// ch09 §5 one stretch: columns start..stop of curline
static void store_wall_range(int start, int stop) {
    if (ds_n == MAXDRAWSEGS) return;                   // ch09 §15: further stretches aren't drawn
    drawseg_t *d = &drawsegs[ds_n];
    sidedef = G(curline, SG_SIDE);
    linedef = G(curline, SG_LINE);
    S(linedef, LN_FLAGS, G(linedef, LN_FLAGS) | ML_MAPPED);   // ch09 §5.1 seen
    rw_normalangle = (angle_t)G(curline, SG_ANGLE) + ANG90;   // n
    angle_t offsetangle = rw_normalangle - rw_angle1;
    if ((int32_t)offsetangle < 0) offsetangle = 0u - offsetangle;   // size of the signed difference
    if (offsetangle > ANG90) offsetangle = ANG90;                   // (180° gives 0x80000000 -> 90°)
    angle_t distangle = ANG90 - offsetangle;
    fixed_t hyp = point_to_dist(G(curline, SG_V1X), G(curline, SG_V1Y));
    rw_distance = FixedMul(hyp, finesine(distangle >> ANGLETOFINESHIFT));   // D
    d->x1 = rw_x = start; d->x2 = stop; d->curline = curline;
    rw_stopx = stop + 1;
    rw_scale = d->scale1 = scale_from_global_angle(viewangle + xtoviewangle[start]);
    if (stop > start) {
        d->scale2 = scale_from_global_angle(viewangle + xtoviewangle[stop]);
        d->scalestep = rw_scalestep = SUB(d->scale2, rw_scale) / (stop - start);
    } else {
        d->scale2 = d->scale1;
        d->scalestep = rw_scalestep = 0;   // never used for one column
    }
    fixed_t fceil = G(frontsector, SEC_CEILH), ffloor = G(frontsector, SEC_FLOORH);
    fixed_t worldtop = SUB(fceil, viewz), worldbottom = SUB(ffloor, viewz), worldhigh = 0, worldlow = 0;
    midtexture = toptexture = bottomtexture = maskedtexture = 0;
    d->maskedtexturecol = NOCLIP;
    int lflags = G(linedef, LN_FLAGS);
    if (!backsector) {                                 // solid
        midtexture = textrans(G(sidedef, SD_MIDTEX));
        markfloor = markceiling = 1;
        if (lflags & ML_DONTPEGBOTTOM)
            rw_midtexturemid = SUB(ADD(ffloor, R_TextureHeight(G(sidedef, SD_MIDTEX))), viewz);
        else rw_midtexturemid = worldtop;
        rw_midtexturemid = ADD(rw_midtexturemid, G(sidedef, SD_ROWOFS));
        d->silhouette = (SIL_TOP | SIL_BOTTOM);
        d->sprtopclip = SCREENHEIGHTARRAY;
        d->sprbottomclip = NEGONEARRAY;
        d->bsilheight = MAXINT;
        d->tsilheight = MININT;
    } else {
        fixed_t bceil = G(backsector, SEC_CEILH), bfloor = G(backsector, SEC_FLOORH);
        d->sprtopclip = d->sprbottomclip = NOCLIP;
        d->silhouette = 0;
        d->bsilheight = d->tsilheight = 0;
        // ch09 §9.1
        if (ffloor > bfloor) { d->silhouette = SIL_BOTTOM; d->bsilheight = ffloor; }
        else if (bfloor > viewz) { d->silhouette = SIL_BOTTOM; d->bsilheight = MAXINT; }
        if (fceil < bceil) { d->silhouette |= SIL_TOP; d->tsilheight = fceil; }
        else if (bceil < viewz) { d->silhouette |= SIL_TOP; d->tsilheight = MININT; }
        if (bceil <= ffloor) { d->sprbottomclip = NEGONEARRAY; d->bsilheight = MAXINT; d->silhouette |= SIL_BOTTOM; }
        if (bfloor >= fceil) { d->sprtopclip = SCREENHEIGHTARRAY; d->tsilheight = MININT; d->silhouette |= SIL_TOP; }
        worldhigh = SUB(bceil, viewz);
        worldlow = SUB(bfloor, viewz);
        // ch09 §5.3 between two skies
        if (G(frontsector, SEC_CEILPIC) == skyflatnum && G(backsector, SEC_CEILPIC) == skyflatnum) worldtop = worldhigh;
        // ch09 §5.4 which surfaces end here
        markfloor = (worldlow != worldbottom || G(backsector, SEC_FLOORPIC) != G(frontsector, SEC_FLOORPIC)
                     || G(backsector, SEC_LIGHT) != G(frontsector, SEC_LIGHT));
        markceiling = (worldhigh != worldtop || G(backsector, SEC_CEILPIC) != G(frontsector, SEC_CEILPIC)
                       || G(backsector, SEC_LIGHT) != G(frontsector, SEC_LIGHT));
        if (bceil <= ffloor || bfloor >= fceil) markceiling = markfloor = 1;   // shut
        if (worldhigh < worldtop) {                    // upper texture
            toptexture = textrans(G(sidedef, SD_TOPTEX));
            if (lflags & ML_DONTPEGTOP) rw_toptexturemid = worldtop;
            else rw_toptexturemid = SUB(ADD(bceil, R_TextureHeight(G(sidedef, SD_TOPTEX))), viewz);
        }
        if (worldlow > worldbottom) {                  // lower texture
            bottomtexture = textrans(G(sidedef, SD_BOTTEX));
            if (lflags & ML_DONTPEGBOTTOM) rw_bottomtexturemid = worldtop;
            else rw_bottomtexturemid = worldlow;
        }
        rw_toptexturemid = ADD(rw_toptexturemid, G(sidedef, SD_ROWOFS));
        rw_bottomtexturemid = ADD(rw_bottomtexturemid, G(sidedef, SD_ROWOFS));
        if (G(sidedef, SD_MIDTEX)) {                   // wall with holes, drawn later (§10)
            maskedtexture = 1;
            d->maskedtexturecol = maskedtexturecol = lastopening - rw_x;
            lastopening += rw_stopx - rw_x;
        }
    }
    segtextured = midtexture | toptexture | bottomtexture | maskedtexture;
    if (segtextured) {                                 // ch09 §5.5
        angle_t oa = rw_normalangle - rw_angle1;
        if (oa > ANG180) oa = 0u - oa;
        if (oa > ANG90) oa = ANG90;
        rw_offset = FixedMul(hyp, finesine(oa >> ANGLETOFINESHIFT));
        if (rw_normalangle - rw_angle1 < ANG180) rw_offset = -(uint32_t)rw_offset;
        rw_offset = ADD(rw_offset, ADD(G(sidedef, SD_TEXOFS), G(curline, SG_OFFSET)));
        rw_centerangle = ANG90 + viewangle - rw_normalangle;
        if (!fixedcmap) {                              // ch09 §4 light step of a wall
            int lightnum = sector_light(frontsector);
            if (G(curline, SG_V1Y) == G(curline, SG_V2Y)) lightnum--;
            else if (G(curline, SG_V1X) == G(curline, SG_V2X)) lightnum++;
            walllight = clampi(lightnum, 0, LIGHTLEVELS - 1);
        }
    }
    // ch09 §5.4 "but never if"
    if (ffloor >= viewz) markfloor = 0;
    if (fceil <= viewz && G(frontsector, SEC_CEILPIC) != skyflatnum) markceiling = 0;
    // ch09 §5.3 edges in 4096ths of a row
    worldtop >>= 4; worldbottom >>= 4;
    topstep = -(uint32_t)FixedMul(rw_scalestep, worldtop);
    topfrac = SUB(centeryfrac >> 4, FixedMul(worldtop, rw_scale));
    bottomstep = -(uint32_t)FixedMul(rw_scalestep, worldbottom);
    bottomfrac = SUB(centeryfrac >> 4, FixedMul(worldbottom, rw_scale));
    if (backsector) {
        worldhigh >>= 4; worldlow >>= 4;
        if (worldhigh < worldtop) {
            pixhigh = SUB(centeryfrac >> 4, FixedMul(worldhigh, rw_scale));
            pixhighstep = -(uint32_t)FixedMul(rw_scalestep, worldhigh);
        }
        if (worldlow > worldbottom) {
            pixlow = SUB(centeryfrac >> 4, FixedMul(worldlow, rw_scale));
            pixlowstep = -(uint32_t)FixedMul(rw_scalestep, worldlow);
        }
    }
    if (markceiling) ceilingplane = check_plane(ceilingplane, rw_x, rw_stopx - 1);
    if (markfloor) floorplane = check_plane(floorplane, rw_x, rw_stopx - 1);
    render_seg_loop();
    // ch09 §9.1 limits remembered for objects (§15 remembered columns)
    if (((d->silhouette & SIL_TOP) || maskedtexture) && d->sprtopclip == NOCLIP) {
        for (int x = start; x < rw_stopx; x++) clipmem[lastopening + x - start] = ceilingclip[x];
        d->sprtopclip = lastopening - start;
        lastopening += rw_stopx - start;
    }
    if (((d->silhouette & SIL_BOTTOM) || maskedtexture) && d->sprbottomclip == NOCLIP) {
        for (int x = start; x < rw_stopx; x++) clipmem[lastopening + x - start] = floorclip[x];
        d->sprbottomclip = lastopening - start;
        lastopening += rw_stopx - start;
    }
    if (maskedtexture && !(d->silhouette & SIL_TOP)) { d->silhouette |= SIL_TOP; d->tsilheight = MININT; }
    if (maskedtexture && !(d->silhouette & SIL_BOTTOM)) { d->silhouette |= SIL_BOTTOM; d->bsilheight = MAXINT; }
    ds_n++;
}

// ======================================================================= solid-seg clipping (ch09 §5.1)
static void clip_solid_wall_segment(int first, int last) {
    int start = 0, next;
    while (solidsegs[start].last < first - 1) start++;
    if (first < solidsegs[start].first) {
        if (last < solidsegs[start].first - 1) {       // entirely visible: insert a new closed area
            store_wall_range(first, last);
            if (newend + 1 >= MAXSOLID) I_Error("R_ClipSolidWallSegment: solidsegs overflow");
            next = newend; newend++;
            while (next != start) { solidsegs[next] = solidsegs[next - 1]; next--; }
            solidsegs[next].first = first; solidsegs[next].last = last;
            return;
        }
        store_wall_range(first, solidsegs[start].first - 1);
        solidsegs[start].first = first;
    }
    if (last <= solidsegs[start].last) return;
    next = start;
    while (last >= solidsegs[next + 1].first - 1) {
        store_wall_range(solidsegs[next].last + 1, solidsegs[next + 1].first - 1);
        next++;
        if (last <= solidsegs[next].last) { solidsegs[start].last = solidsegs[next].last; goto crunch; }
    }
    store_wall_range(solidsegs[next].last + 1, last);
    solidsegs[start].last = last;
crunch:
    if (next == start) return;
    // ch09 §15 kept mistake: the copy goes one entry too far (stale entry stays, count one too high)
    while (next++ != newend) solidsegs[++start] = solidsegs[next];
    newend = start + 1;
}

static void clip_pass_wall_segment(int first, int last) {
    int start = 0;
    while (solidsegs[start].last < first - 1) start++;
    if (first < solidsegs[start].first) {
        if (last < solidsegs[start].first - 1) { store_wall_range(first, last); return; }
        store_wall_range(first, solidsegs[start].first - 1);
    }
    if (last <= solidsegs[start].last) return;
    while (last >= solidsegs[start + 1].first - 1) {
        store_wall_range(solidsegs[start].last + 1, solidsegs[start + 1].first - 1);
        start++;
        if (last <= solidsegs[start].last) return;
    }
    store_wall_range(solidsegs[start].last + 1, last);
}

// ch09 §5.1 columns and kind of a wall piece
static void add_line(int32_t seg) {
    curline = seg;
    angle_t angle1 = point_to_angle(G(seg, SG_V1X), G(seg, SG_V1Y));
    angle_t angle2 = point_to_angle(G(seg, SG_V2X), G(seg, SG_V2Y));
    angle_t span = angle1 - angle2;
    if (span >= ANG180) return;                        // seen from behind
    rw_angle1 = angle1;
    angle1 -= viewangle; angle2 -= viewangle;
    angle_t tspan = angle1 + clipangle;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return; angle1 = clipangle; }
    tspan = clipangle - angle2;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return; angle2 = 0u - clipangle; }
    int x1 = viewangletox[(angle1 + ANG90) >> ANGLETOFINESHIFT];
    int x2 = viewangletox[(angle2 + ANG90) >> ANGLETOFINESHIFT];
    if (x1 == x2) return;
    backsector = G(seg, SG_BACKSEC);
    if (!backsector) goto clipsolid;
    {
        fixed_t bceil = G(backsector, SEC_CEILH), bfloor = G(backsector, SEC_FLOORH);
        fixed_t fceil = G(frontsector, SEC_CEILH), ffloor = G(frontsector, SEC_FLOORH);
        if (bceil <= ffloor || bfloor >= fceil) goto clipsolid;          // shut
        if (bceil != fceil || bfloor != ffloor) goto clippass;           // open
        if (G(backsector, SEC_CEILPIC) == G(frontsector, SEC_CEILPIC) && G(backsector, SEC_FLOORPIC) == G(frontsector, SEC_FLOORPIC)
            && G(backsector, SEC_LIGHT) == G(frontsector, SEC_LIGHT) && G(G(seg, SG_SIDE), SD_MIDTEX) == 0)
            return;                                                      // nothing to see
    }
clippass:
    clip_pass_wall_segment(x1, x2 - 1);
    return;
clipsolid:
    clip_solid_wall_segment(x1, x2 - 1);
}

// ch09 §5.1 "Is a box visible?"
static const int checkcoord[12][4] = {
    {3,0,2,1}, {3,0,2,0}, {3,1,2,0}, {0,0,0,0}, {2,0,2,1}, {0,0,0,0},
    {3,1,3,0}, {0,0,0,0}, {2,0,3,1}, {2,1,3,1}, {2,1,3,0}, {0,0,0,0} };
static int check_bbox(int32_t box) {          // box: word address of top,bottom,left,right
    fixed_t top = G(box, 0), bottom = G(box, 1), left = G(box, 2), right = G(box, 3);
    int boxx, boxy;
    if (viewx <= left) boxx = 0; else if (viewx < right) boxx = 1; else boxx = 2;
    if (viewy >= top) boxy = 0; else if (viewy > bottom) boxy = 1; else boxy = 2;
    int boxpos = (boxy << 2) + boxx;
    if (boxpos == 5) return 1;
    fixed_t x1 = G(box, checkcoord[boxpos][0]), y1 = G(box, checkcoord[boxpos][1]);
    fixed_t x2 = G(box, checkcoord[boxpos][2]), y2 = G(box, checkcoord[boxpos][3]);
    angle_t angle1 = point_to_angle(x1, y1) - viewangle;
    angle_t angle2 = point_to_angle(x2, y2) - viewangle;
    angle_t span = angle1 - angle2;
    if (span >= ANG180) return 1;
    angle_t tspan = angle1 + clipangle;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return 0; angle1 = clipangle; }
    tspan = clipangle - angle2;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return 0; angle2 = 0u - clipangle; }
    int sx1 = viewangletox[(angle1 + ANG90) >> ANGLETOFINESHIFT];
    int sx2 = viewangletox[(angle2 + ANG90) >> ANGLETOFINESHIFT];
    if (sx1 == sx2) return 0;
    sx2--;
    int start = 0;
    while (solidsegs[start].last < sx2) start++;
    if (sx1 >= solidsegs[start].first && sx2 <= solidsegs[start].last) return 0;
    return 1;
}

// ======================================================================= objects (ch09 §8)
static int spritelight;          // row of scalelight for the objects of the current sector

static void project_sprite(int32_t thing) {
    fixed_t tr_x = SUB(G(thing, MO_X), viewx), tr_y = SUB(G(thing, MO_Y), viewy);
    fixed_t gxt = FixedMul(tr_x, viewcos), gyt = -(uint32_t)FixedMul(tr_y, viewsin);
    fixed_t tz = SUB(gxt, gyt);                        // depth
    if (tz < MINZ) return;
    fixed_t xscale = FixedDiv(projection, tz);         // column scale a
    gxt = -(uint32_t)FixedMul(tr_x, viewsin); gyt = FixedMul(tr_y, viewcos);
    fixed_t tx = -(uint32_t)ADD(gyt, gxt);              // side distance q
    if (ABS(tx) > MUL(tz, 4)) return;                  // 4 x depth wraps (kept)
    int sprite = G(thing, MO_SPRITE), frame = G(thing, MO_FRAME);
    if (sprite < 0 || sprite >= NUMSPRITES) I_Error("R_ProjectSprite: invalid sprite number %d", sprite);
    int32_t sd0 = SPRDEF_BASE + sprite * 29 * 16;
    if ((frame & 0x7fff) >= G(sd0, SF_NUMFRAMES)) I_Error("R_ProjectSprite: invalid sprite frame %d : %d", sprite, frame);
    int32_t sf = sd0 + (frame & 0x7fff) * 16;
    int lump, flip;
    if (G(sf, SF_ROTATE) == 1) {                       // ch09 §8.1 step 4
        angle_t ang = point_to_angle(G(thing, MO_X), G(thing, MO_Y));
        unsigned rot = (ang - (angle_t)G(thing, MO_ANGLE) + (unsigned)(ANG45 / 2) * 9) >> 29;
        lump = G(sf, SF_LUMP + rot); flip = (G(sf, SF_FLIP) >> rot) & 1;
    } else { lump = G(sf, SF_LUMP); flip = G(sf, SF_FLIP) & 1; }
    uint32_t pb = W_LumpPos(lump);
    fixed_t swidth = MUL(RS16(pb), FRACUNIT), soffset = MUL(RS16(pb + 4), FRACUNIT), stopoff = MUL(RS16(pb + 6), FRACUNIT);
    tx = SUB(tx, soffset);
    int x1 = ADD(centerxfrac, FixedMul(tx, xscale)) >> FRACBITS;   // ch09 §8.2
    if (x1 > viewwidth) return;
    tx = ADD(tx, swidth);
    int x2 = (ADD(centerxfrac, FixedMul(tx, xscale)) >> FRACBITS) - 1;
    if (x2 < 0) return;
    vissprite_t *vis = &vissprites[num_vissprites < MAXVISSPRITES ? num_vissprites++ : MAXVISSPRITES];
    vis->mobjflags = G(thing, MO_FLAGS);
    vis->scale = MUL(xscale, 1 << detailshift);
    vis->gx = G(thing, MO_X); vis->gy = G(thing, MO_Y);
    vis->gz = G(thing, MO_Z);
    vis->gzt = ADD(G(thing, MO_Z), stopoff);
    vis->texturemid = SUB(vis->gzt, viewz);
    vis->x1 = x1 < 0 ? 0 : x1;
    vis->x2 = x2 >= viewwidth ? viewwidth - 1 : x2;
    fixed_t iscale = FixedDiv(FRACUNIT, xscale);
    if (flip) { vis->startfrac = swidth - 1; vis->xiscale = -(uint32_t)iscale; }
    else { vis->startfrac = 0; vis->xiscale = iscale; }
    if (vis->x1 > x1) vis->startfrac = ADD(vis->startfrac, MUL(vis->xiscale, vis->x1 - x1));
    vis->patch = lump;
    if (vis->mobjflags & MF_SHADOWED) vis->colormap = -1;          // ch09 §4 order of cases
    else if (fixedcmap) vis->colormap = fixedcmap;
    else if (frame & 0x8000) vis->colormap = 0;
    else {
        int index = xscale >> (12 - detailshift);
        if (index >= MAXLIGHTSCALE) index = MAXLIGHTSCALE - 1;
        vis->colormap = scalelight[spritelight][index];
    }
}

static void add_sprites(int32_t sec) {                 // ch09 §8.1
    if (G(sec, SEC_RVALID) == framecount) return;
    S(sec, SEC_RVALID, framecount);
    spritelight = clampi(sector_light(sec), 0, LIGHTLEVELS - 1);
    for (int32_t th = G(sec, SEC_THINGLIST); th; th = G(th, MO_SNEXT)) project_sprite(th);
}

// ch09 §8.3 strips of a column.  post: first strip head; postlimit: heads at or after it aren't read
static int mfloorclip, mceilingclip;                   // clipmem bases
static fixed_t sprtopscreen, spryscale;
static void draw_masked_column(uint32_t post, uint32_t postlimit, uint32_t srcend, int fuzz) {
    fixed_t basetexturemid = dc.texturemid;
    while (post < postlimit && RB(post) != 0xff) {
        int topdelta = RB(post), length = RB(post + 1);
        fixed_t topscreen = ADD(sprtopscreen, MUL(spryscale, topdelta));
        fixed_t bottomscreen = ADD(topscreen, MUL(spryscale, length));
        dc.yl = ADD(topscreen, FRACUNIT - 1) >> FRACBITS;
        dc.yh = SUB(bottomscreen, 1) >> FRACBITS;
        if (dc.yh >= clipmem[mfloorclip + dc.x]) dc.yh = clipmem[mfloorclip + dc.x] - 1;
        if (dc.yl <= clipmem[mceilingclip + dc.x]) dc.yl = clipmem[mceilingclip + dc.x] + 1;
        if (dc.yl <= dc.yh) {
            dc.src = post + 3; dc.srcend = srcend;
            dc.texturemid = SUB(basetexturemid, topdelta << FRACBITS);
            if (fuzz) draw_fuzz_column(); else draw_column();
        }
        post += length + 4;
    }
    dc.texturemid = basetexturemid;
}

static void draw_vis_sprite(vissprite_t *vis) {
    uint32_t pb = W_LumpPos(vis->patch), pend = pb + (uint32_t)W_LumpLen(vis->patch);
    int fuzz = vis->colormap < 0;
    dc.cmap = fuzz ? 0 : vis->colormap;
    dc.translate = fuzz ? 0 : (vis->mobjflags & MF_COLOR) >> 26;     // ch09 §12.2
    dc.iscale = ABS(vis->xiscale) >> detailshift;
    dc.texturemid = vis->texturemid;
    fixed_t frac = vis->startfrac;
    spryscale = vis->scale;
    sprtopscreen = SUB(centeryfrac, FixedMul(dc.texturemid, spryscale));
    int width = RS16(pb);
    for (dc.x = vis->x1; dc.x <= vis->x2; dc.x++, frac = ADD(frac, vis->xiscale)) {
        int texturecolumn = frac >> FRACBITS;
        if (texturecolumn < 0 || texturecolumn >= width) I_Error("R_DrawSpriteRange: bad texturecolumn");
        draw_masked_column(pb + (uint32_t)R32(pb + 8 + 4 * texturecolumn), pend, pend, fuzz);
    }
}

// ch09 §10 walls with holes, columns x1..x2 of drawseg d
static void render_masked_seg_range(drawseg_t *d, int x1, int x2) {
    int32_t seg = d->curline;
    int32_t fs = G(seg, SG_FRONTSEC), bs = G(seg, SG_BACKSEC);
    int32_t side = G(seg, SG_SIDE);
    int texnum = textrans(G(side, SD_MIDTEX));
    int lightnum = sector_light(fs);                   // front sector of the wall piece itself
    if (G(seg, SG_V1Y) == G(seg, SG_V2Y)) lightnum--;
    else if (G(seg, SG_V1X) == G(seg, SG_V2X)) lightnum++;
    walllight = clampi(lightnum, 0, LIGHTLEVELS - 1);
    int mcol = d->maskedtexturecol;
    fixed_t step = d->scalestep;
    spryscale = ADD(d->scale1, MUL(x1 - d->x1, step));
    mfloorclip = d->sprbottomclip; mceilingclip = d->sprtopclip;
    fixed_t mid;
    if (G(G(seg, SG_LINE), LN_FLAGS) & ML_DONTPEGBOTTOM) {
        mid = G(fs, SEC_FLOORH) > G(bs, SEC_FLOORH) ? G(fs, SEC_FLOORH) : G(bs, SEC_FLOORH);
        mid = SUB(ADD(mid, R_TextureHeight(texnum)), viewz);    // height of the texture SHOWN
    } else {
        mid = G(fs, SEC_CEILH) < G(bs, SEC_CEILH) ? G(fs, SEC_CEILH) : G(bs, SEC_CEILH);
        mid = SUB(mid, viewz);
    }
    dc.texturemid = ADD(mid, G(side, SD_ROWOFS));
    dc.translate = 0;
    uint32_t comp = F(TX(texnum), TX_COMPOSITE);
    uint32_t compend = comp + F(TX(texnum), TX_COMPSIZE);
    for (dc.x = x1; dc.x <= x2; dc.x++) {
        if (clipmem[mcol + dc.x] != 32767) {
            dc.cmap = wall_cmap(spryscale);
            sprtopscreen = SUB(centeryfrac, FixedMul(dc.texturemid, spryscale));
            dc.iscale = spryscale ? (int32_t)(0xffffffffu / (uint32_t)spryscale) : -1;
            uint32_t w1, w0 = (uint32_t)texcol_entry(texnum, clipmem[mcol + dc.x], &w1);
            if (w0 & 0x80000000u) {                    // put-together column: colors read as strip heads
                uint32_t a = w0 & 0x7fffffffu;
                if (a != comp)                         // first put-together column: nothing drawn
                    draw_masked_column(a - 3, compend, 0xFFFFFFFFu, 0);
            } else draw_masked_column(w0, 0xFFFFFFFFu, w1, 0);
            clipmem[mcol + dc.x] = 32767;
        }
        spryscale = ADD(spryscale, step);
    }
}

// ch09 §9.2 hiding and drawing one object
static void draw_sprite(vissprite_t *spr) {
    int16_t *cb = &clipmem[SPRCLIP_BOT], *ct = &clipmem[SPRCLIP_TOP];
    for (int x = spr->x1; x <= spr->x2; x++) cb[x] = ct[x] = -2;
    for (int i = ds_n - 1; i >= 0; i--) {              // from the last drawn stretch to the first
        drawseg_t *d = &drawsegs[i];
        if (d->x1 > spr->x2 || d->x2 < spr->x1 || (!d->silhouette && d->maskedtexturecol == NOCLIP)) continue;
        int r1 = d->x1 < spr->x1 ? spr->x1 : d->x1;
        int r2 = d->x2 > spr->x2 ? spr->x2 : d->x2;
        fixed_t lowscale, scale;
        if (d->scale1 > d->scale2) { lowscale = d->scale2; scale = d->scale1; }
        else { lowscale = d->scale1; scale = d->scale2; }
        if (scale < spr->scale || (lowscale < spr->scale && !point_on_seg_side(spr->gx, spr->gy, d->curline))) {
            if (d->maskedtexturecol != NOCLIP) render_masked_seg_range(d, r1, r2);   // behind (step 2)
            continue;
        }
        int sil = d->silhouette;                       // step 3, rules of §9.1
        if (spr->gz >= d->bsilheight) sil &= ~SIL_BOTTOM;
        if (spr->gzt <= d->tsilheight) sil &= ~SIL_TOP;
        for (int x = r1; x <= r2; x++) {               // the first stretch found decides; -2 = none yet
            if ((sil & SIL_BOTTOM) && cb[x] == -2) cb[x] = clipmem[d->sprbottomclip + x];
            if ((sil & SIL_TOP) && ct[x] == -2) ct[x] = clipmem[d->sprtopclip + x];
        }
    }
    for (int x = spr->x1; x <= spr->x2; x++) {
        if (cb[x] == -2) cb[x] = viewheight;
        if (ct[x] == -2) ct[x] = -1;
    }
    mfloorclip = SPRCLIP_BOT; mceilingclip = SPRCLIP_TOP;
    draw_vis_sprite(spr);
}

// ch09 §11 weapon and flash pictures
static void draw_psprite(int state, fixed_t sx, fixed_t sy) {
    int sprite = states[state][ST_SPRITE], frame = states[state][ST_FRAME];
    if (sprite < 0 || sprite >= NUMSPRITES) I_Error("R_DrawPSprite: invalid sprite number %d", sprite);
    int32_t sd0 = SPRDEF_BASE + sprite * 29 * 16;
    if ((frame & 0x7fff) >= G(sd0, SF_NUMFRAMES)) I_Error("R_DrawPSprite: invalid sprite frame %d : %d", sprite, frame);
    int32_t sf = sd0 + (frame & 0x7fff) * 16;
    int lump = G(sf, SF_LUMP), flip = G(sf, SF_FLIP) & 1;   // view 1 or the only one
    uint32_t pb = W_LumpPos(lump);
    fixed_t swidth = MUL(RS16(pb), FRACUNIT), soffset = MUL(RS16(pb + 4), FRACUNIT), stopoff = MUL(RS16(pb + 6), FRACUNIT);
    fixed_t tx = SUB(sx, 160 * FRACUNIT);
    tx = SUB(tx, soffset);
    int x1 = ADD(centerxfrac, FixedMul(tx, pspritescale)) >> FRACBITS;
    if (x1 > viewwidth) return;
    tx = ADD(tx, swidth);
    int x2 = (ADD(centerxfrac, FixedMul(tx, pspritescale)) >> FRACBITS) - 1;
    if (x2 < 0) return;
    vissprite_t v, *vis = &v;
    vis->mobjflags = 0;                                // player colors don't apply
    vis->texturemid = SUB((100 << FRACBITS) + FRACUNIT / 2, SUB(sy, stopoff));
    vis->x1 = x1 < 0 ? 0 : x1;
    vis->x2 = x2 >= viewwidth ? viewwidth - 1 : x2;
    vis->scale = pspritescale << detailshift;
    if (flip) { vis->xiscale = -pspriteiscale; vis->startfrac = swidth - 1; }
    else { vis->xiscale = pspriteiscale; vis->startfrac = 0; }
    if (vis->x1 > x1) vis->startfrac = ADD(vis->startfrac, MUL(vis->xiscale, vis->x1 - x1));
    vis->patch = lump;
    int invis = G(viewplayer, P_POWERS + 2);
    if (invis > 4 * 32 || (invis & 8)) vis->colormap = -1;          // shadow, blinks at the end
    else if (fixedcmap) vis->colormap = fixedcmap;
    else if (frame & 0x8000) vis->colormap = 0;
    else vis->colormap = scalelight[spritelight][MAXLIGHTSCALE - 1];   // j = 47
    draw_vis_sprite(vis);
}

static void draw_player_sprites(void) {
    int32_t mo = G(viewplayer, P_MO);
    int32_t sec = G(G(mo, MO_SUBSEC), SS_SECTOR);      // sector the body is in
    spritelight = clampi(sector_light(sec), 0, LIGHTLEVELS - 1);
    mfloorclip = SCREENHEIGHTARRAY; mceilingclip = NEGONEARRAY;
    if (G(viewplayer, P_PSP0_STATE))
        draw_psprite(G(viewplayer, P_PSP0_STATE), G(viewplayer, P_PSP0_SX), G(viewplayer, P_PSP0_SY));
    mfloorclip = SCREENHEIGHTARRAY; mceilingclip = NEGONEARRAY;
    if (G(viewplayer, P_PSP1_STATE))
        draw_psprite(G(viewplayer, P_PSP1_STATE), G(viewplayer, P_PSP1_SX), G(viewplayer, P_PSP1_SY));
}

// ch09 §9.2 order: by scale, smallest first; equal scales in the order looked at (stable selection)
static void sort_vis_sprites(void) {
    static uint8_t used[MAXVISSPRITES];
    for (int i = 0; i < num_vissprites; i++) used[i] = 0;
    for (int n = 0; n < num_vissprites; n++) {
        int best = -1; fixed_t bestscale = MAXINT;
        for (int i = 0; i < num_vissprites; i++)
            if (!used[i] && (best < 0 || vissprites[i].scale < bestscale)) { bestscale = vissprites[i].scale; best = i; }
        used[best] = 1; vsorted[n] = best;
    }
}

static void draw_masked(void) {
    sort_vis_sprites();
    for (int n = 0; n < num_vissprites; n++) draw_sprite(&vissprites[vsorted[n]]);   // ch09 §13 step 4
    for (int i = ds_n - 1; i >= 0; i--)                // step 5: remaining walls with holes, last first
        if (drawsegs[i].maskedtexturecol != NOCLIP) render_masked_seg_range(&drawsegs[i], drawsegs[i].x1, drawsegs[i].x2);
    draw_player_sprites();                             // step 6
    // TODO(render): -left/-right side screens (view angle +90°/+270°, no weapon, ch09 §3) not modelled
}

// ======================================================================= BSP walk (ch09 §5.1)
static void render_subsector(int num) {
    if (num >= numsubsectors) I_Error("R_Subsector: ss %d with numss = %d", num, numsubsectors);
    int32_t sub = SSECP(num);
    frontsector = G(sub, SS_SECTOR);
    int count = G(sub, SS_NUMLINES), first = G(sub, SS_FIRSTLINE);
    fixed_t ffloor = G(frontsector, SEC_FLOORH), fceil = G(frontsector, SEC_CEILH);
    if (ffloor < viewz)                                // step 1: floor, then ceiling, get a surface
        floorplane = find_plane(ffloor, G(frontsector, SEC_FLOORPIC), G(frontsector, SEC_LIGHT));
    else floorplane = -1;
    if (fceil > viewz || G(frontsector, SEC_CEILPIC) == skyflatnum)
        ceilingplane = find_plane(fceil, G(frontsector, SEC_CEILPIC), G(frontsector, SEC_LIGHT));
    else ceilingplane = -1;
    add_sprites(frontsector);                          // step 2
    for (int i = 0; i < count; i++) add_line(SEGP(first + i));   // step 3
    if (newend > 32) I_Error("R_Subsector: solidsegs overflow (%d)", newend);   // ch09 §15
}

static void render_bsp(void) {
    static int32_t stk_node[BSPSTACK];
    static uint8_t stk_side[BSPSTACK];
    int sp = 0;
    if (numnodes == 0) { render_subsector(0); return; }
    int cur = numnodes - 1;
    for (;;) {
        while (!(cur & 0x8000)) {                      // a split: visit the eye's side first
            int32_t nd = NODEP(cur);
            int side = point_on_side(viewx, viewy, G(nd, ND_X), G(nd, ND_Y), G(nd, ND_DX), G(nd, ND_DY));
            if (sp == BSPSTACK) I_Error("R_RenderBSPNode: stack overflow");
            stk_node[sp] = cur; stk_side[sp] = side; sp++;
            cur = G(nd, side ? ND_CHILD1 : ND_CHILD0) & 0xffff;
        }
        render_subsector(cur & 0x7fff);
        for (;;) {                                     // then the other side, if its box may be visible
            if (sp == 0) return;
            sp--;
            int32_t nd = NODEP(stk_node[sp]);
            int other = stk_side[sp] ^ 1;
            if (check_bbox(nd + (other ? ND_BBOX1 : ND_BBOX0))) {
                cur = G(nd, other ? ND_CHILD1 : ND_CHILD0) & 0xffff;
                break;
            }
        }
    }
}

void R_RenderPlayerView(int32_t player) {
    if (setsizeneeded) R_ExecuteSetViewSize();        // normally done by the caller at picture start
    // R_SetupFrame (ch09 §3)
    viewplayer = player;
    int32_t mo = G(player, P_MO);
    viewx = G(mo, MO_X); viewy = G(mo, MO_Y);
    viewangle = (angle_t)G(mo, MO_ANGLE);
    extralight = G(player, P_EXTRALIGHT);
    viewz = G(player, P_VIEWZ);
    viewsin = finesine(viewangle >> ANGLETOFINESHIFT);
    viewcos = finecosine(viewangle >> ANGLETOFINESHIFT);
    fixedcmap = G(player, P_FIXEDCMAP);
    framecount++;
    // clear
    solidsegs[0].first = -0x7fffffff; solidsegs[0].last = -1;
    solidsegs[1].first = viewwidth; solidsegs[1].last = 0x7fffffff;
    newend = 2;
    ds_n = 0;
    clear_planes();
    num_vissprites = 0;
    render_bsp();                                      // ch09 §13 step 2
    draw_planes();                                     // step 3
    draw_masked();                                     // steps 4..6
}

// ======================================================================= screen helpers (ch09 §1, §14.1)
uint32_t V_PatchByName(const char *name) {
    uint32_t n0, n1;
    name8(name, &n0, &n1);
    return W_LumpPos(W_GetNumForName(n0, n1));
}

static void draw_patch_to(uint8_t *dst, int x, int y, uint32_t pb, int flip) {
    int w = RS16(pb), h = RS16(pb + 2);
    y -= RS16(pb + 6); x -= RS16(pb + 4);
    if (x < 0 || x + w > SW || y < 0 || y + h > SH) I_Error("Bad V_DrawPatch");   // ch09 §1.2
    for (int col = 0; col < w; col++) {
        uint32_t post = pb + (uint32_t)R32(pb + 8 + 4 * (flip ? w - 1 - col : col));
        while (RB(post) != 0xff) {
            int len = RB(post + 1);
            int p = (y + RB(post)) * SW + x + col;
            for (int i = 0; i < len; i++, p += SW)
                if (p < 64000) dst[p] = RB(post + 3 + i);   // strips longer than the picture: clipped to the screen
            post += len + 4;
        }
    }
}
void V_DrawPatch(int x, int y, uint32_t patch_ba, int flip) { draw_patch_to(screen, x, y, patch_ba, flip); }

static int bg_key = -1;              // (view size, place, edition) the back buffer was built for
void R_FillBackScreen(void) {
    bg_key = (scaledviewwidth << 9) | (viewheight << 1) | (is_doom2 ? 1 : 0);
    if (scaledviewwidth == SW) return;
    uint32_t src = V_PatchByName(is_doom2 ? "GRNROCK" : "FLOOR7_2");   // ch09 §14.1 step 1
    for (int y = 0; y < 168; y++)
        for (int x = 0; x < SW; x++) backscreen[y * SW + x] = RB(src + ((y & 63) << 6) + (x & 63));
    int l = viewwindowx, t = viewwindowy, w = scaledviewwidth, h = viewheight;
    uint32_t p = V_PatchByName("BRDR_T");             // step 2, in this order
    for (int x = 0; x < w; x += 8) draw_patch_to(backscreen, l + x, t - 8, p, 0);
    p = V_PatchByName("BRDR_B");
    for (int x = 0; x < w; x += 8) draw_patch_to(backscreen, l + x, t + h, p, 0);
    p = V_PatchByName("BRDR_L");
    for (int y = 0; y < h; y += 8) draw_patch_to(backscreen, l - 8, t + y, p, 0);
    p = V_PatchByName("BRDR_R");
    for (int y = 0; y < h; y += 8) draw_patch_to(backscreen, l + w, t + y, p, 0);
    draw_patch_to(backscreen, l - 8, t - 8, V_PatchByName("BRDR_TL"), 0);
    draw_patch_to(backscreen, l + w, t - 8, V_PatchByName("BRDR_TR"), 0);
    draw_patch_to(backscreen, l - 8, t + h, V_PatchByName("BRDR_BL"), 0);
    draw_patch_to(backscreen, l + w, t + h, V_PatchByName("BRDR_BR"), 0);
}

void R_VideoErase(int ofs, int count) {
    if (bg_key != ((scaledviewwidth << 9) | (viewheight << 1) | (is_doom2 ? 1 : 0))) R_FillBackScreen();   // edition set after R_Init
    if (ofs < 0 || count <= 0 || ofs + count > 64000) return;
    memcpy(screen + ofs, backscreen + ofs, count);
}

// ch09 §14.1: whole border = rows 0..167 outside the view, from the pattern
void R_DrawViewBorder(void) {
    if (scaledviewwidth == SW) return;
    int top = (168 - viewheight) / 2, side = (SW - scaledviewwidth) / 2;
    R_VideoErase(0, top * SW + side);                  // top and one line of the left side
    int ofs = (viewheight + top) * SW - side;
    R_VideoErase(ofs, top * SW + side);                // one line of the right side and the bottom
    ofs = top * SW + SW - side;
    for (int i = 1; i < viewheight; i++) { R_VideoErase(ofs, side * 2); ofs += SW; }
}

// ch09 §1.3 colors on the display: palette, gamma curve 0, lowest two bits cleared
void V_WritePPMScaled(const char *path, int palette, int scale) {
    FILE *f = fopen(path, "wb");
    if (!f) { fprintf(stderr, "cannot write %s\n", path); return; }
    if (scale < 1) scale = 1;
    if (scale > 2) scale = 2;
    fprintf(f, "P6\n%d %d\n255\n", SW * scale, SH * scale);
    uint32_t pal = playpal_ba + 768 * palette;
    static uint8_t row[SW * 2 * 3];
    for (int y = 0; y < SH; y++) {
        for (int x = 0; x < SW; x++)
            for (int s = 0; s < scale; s++)
                for (int c = 0; c < 3; c++)
                    row[(x * scale + s) * 3 + c] = gammatab[0][RB(pal + screen[y * SW + x] * 3 + c)] & 0xfc;
        for (int s = 0; s < scale; s++) fwrite(row, 1, SW * scale * 3, f);
    }
    fclose(f);
}
void V_WritePPM(const char *path, int palette) { V_WritePPMScaled(path, palette, 1); }
