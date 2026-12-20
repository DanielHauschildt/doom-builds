#include <stdio.h>
#include <stdlib.h>
// p_maputl.c -- map utilities of ch 05: the four side tests, crossing fraction, line opening,
// block/sector linking, blockmap iteration, traces (path traversal) with the crossing overflow.
// C reference model (testbench only). GPLv2.
//
// REGISTERS (globals defined here):
//   validcount                    game.h: search stamp for lines/sectors (05 §2 "tested at most once")
//   opentop, openbottom, openrange, lowfloor   game.h: the "last opening" (00 §5, 05 §1.5)
//   trace (x,y,dx,dy)             world.h: the current trace (05 §7)
//   intercept_n                   world.h: number of crossings of the current trace
//   bulletslope                   world.h: player's last gun aim slope (07 §3.1), written by 05 §14.2
#include "game.h"

int32_t validcount;
fixed_t opentop, openbottom, openrange, lowfloor;
divline_t trace;
int32_t intercept_n;
fixed_t bulletslope;

static inline int32_t isize(int32_t v) { return v < 0 ? (int32_t)(0u - (uint32_t)v) : v; }   // 02 §1 "size"

// ======================= 05 §1.1 side of a line =======================
// Returns 0 = front, 1 = back.  Products A,B use the line lengths in whole units as raw numbers.
int P_PointOnLineSide(fixed_t x, fixed_t y, int32_t line) {
    fixed_t lx = G(line, LN_V1X), ly = G(line, LN_V1Y);
    fixed_t ldx = G(line, LN_DX), ldy = G(line, LN_DY);
    if (!ldx) {                                   // vertical (also both lengths 0)
        if (x <= lx) return ldy > 0;
        return ldy < 0;
    }
    if (!ldy) {                                   // horizontal
        if (y <= ly) return ldx < 0;
        return ldx > 0;
    }
    fixed_t dx = x - lx, dy = y - ly;
    fixed_t left = FixedMul(ldy >> FRACBITS, dx);     // product A
    fixed_t right = FixedMul(dy, ldx >> FRACBITS);    // product B
    if (right < left) return 0;                   // front if B < A
    return 1;                                     // on the line counts as back
}

// ======================= 05 §1.2 side of a trace =======================
int P_PointOnDivlineSide(fixed_t x, fixed_t y, divline_t *dl) {
    if (!dl->dx) {
        if (x <= dl->x) return dl->dy > 0;
        return dl->dy < 0;
    }
    if (!dl->dy) {
        if (y <= dl->y) return dl->dx < 0;
        return dl->dx > 0;
    }
    fixed_t dx = x - dl->x, dy = y - dl->y;
    // step 1: odd number of negative values among dx_line, dy_line, dx, dy
    if ((uint32_t)(dl->dy ^ dl->dx ^ dx ^ dy) & 0x80000000u) {
        if ((uint32_t)(dl->dy ^ dx) & 0x80000000u) return 1;   // exactly one of y length, x offset negative
        return 0;
    }
    // step 2: products of the values /256 (floor)
    fixed_t left = FixedMul(dl->dy >> 8, dx >> 8);
    fixed_t right = FixedMul(dy >> 8, dl->dx >> 8);
    if (right < left) return 0;
    return 1;
}

// Box against a line (used by 05 §3.3): returns 0/1 if all corners on one side, -1 if it straddles.
// Diagonal lines use the corner pairs of 05 §3.3 with the test of §1.1.
int P_BoxOnLineSide(fixed_t *box, int32_t line) {
    int p1 = 0, p2 = 0;
    fixed_t v1x = G(line, LN_V1X), v1y = G(line, LN_V1Y);
    switch (G(line, LN_SLOPE)) {
    case 0:   // horizontal
        p1 = box[BOXTOP] > v1y; p2 = box[BOXBOTTOM] > v1y;
        if (G(line, LN_DX) < 0) { p1 ^= 1; p2 ^= 1; }
        break;
    case 1:   // vertical
        p1 = box[BOXRIGHT] < v1x; p2 = box[BOXLEFT] < v1x;
        if (G(line, LN_DY) < 0) { p1 ^= 1; p2 ^= 1; }
        break;
    case 2:   // rising: top left and bottom right corners
        p1 = P_PointOnLineSide(box[BOXLEFT], box[BOXTOP], line);
        p2 = P_PointOnLineSide(box[BOXRIGHT], box[BOXBOTTOM], line);
        break;
    case 3:   // falling: top right and bottom left corners
        p1 = P_PointOnLineSide(box[BOXRIGHT], box[BOXTOP], line);
        p2 = P_PointOnLineSide(box[BOXLEFT], box[BOXBOTTOM], line);
        break;
    }
    if (p1 == p2) return p1;
    return -1;
}

void P_MakeDivline(int32_t line, divline_t *dl) {
    dl->x = G(line, LN_V1X); dl->y = G(line, LN_V1Y);
    dl->dx = G(line, LN_DX); dl->dy = G(line, LN_DY);
}

// ======================= 05 §1.4 crossing fraction =======================
// v2 = the trace (x,y,p,q), v1 = the other line (u,v,r,s).
fixed_t P_InterceptVector(divline_t *v2, divline_t *v1) {
    fixed_t den = FixedMul(v1->dy >> 8, v2->dx) - FixedMul(v1->dx >> 8, v2->dy);
    if (den == 0) return 0;                       // divisor 0 => fraction 0
    fixed_t num = FixedMul((v1->x - v2->x) >> 8, v1->dy) + FixedMul((v2->y - v1->y) >> 8, v1->dx);
    return FixedDiv(num, den);
}

// ======================= 05 §1.5 opening of a line =======================
// Without a back side only openrange = 0; the edges keep the last opening (original mistake kept).
void P_LineOpening(int32_t line) {
    if (G(line, LN_SIDENUM1) == -1) { openrange = 0; return; }
    int32_t front = G(line, LN_FRONTSEC), back = G(line, LN_BACKSEC);
    fixed_t fc = G(front, SEC_CEILH), bc = G(back, SEC_CEILH);
    fixed_t ff = G(front, SEC_FLOORH), bf = G(back, SEC_FLOORH);
    opentop = fc < bc ? fc : bc;
    if (ff > bf) { openbottom = ff; lowfloor = bf; }
    else { openbottom = bf; lowfloor = ff; }
    openrange = opentop - openbottom;
}

// ======================= 05 §2 blocks and object lists =======================
// Cell index row*columns+column into BLOCKLINKS, or -1 if outside the grid.  After the overflow of
// 05 §14.2 the grid may be larger than the BLOCKLINKS region; such cells are treated as empty
// (the original read/wrote unrelated memory there: undefined).
static int32_t cell_index(int x, int y) {
    if (x < 0 || y < 0 || x >= bmapwidth || y >= bmapheight) return -1;
    int64_t i = (int64_t)y * bmapwidth + x;
    if (i >= BLOCKLINKS_CELLS) return -1;   // TODO(world): only reachable after 05 §14.2 overflow
    return (int32_t)i;
}

// 05 §2: leave the sector list and the cell list.
void P_UnsetThingPosition(int32_t mo) {
    int32_t flags = G(mo, MO_FLAGS);
    if (!(flags & MF_NOT_IN_SECTOR_LIST)) {
        int32_t sn = G(mo, MO_SNEXT), sp = G(mo, MO_SPREV);
        if (sn) S(sn, MO_SPREV, sp);
        if (sp) S(sp, MO_SNEXT, sn);
        else S(G(G(mo, MO_SUBSEC), SS_SECTOR), SEC_THINGLIST, sn);
    }
    if (!(flags & MF_NOT_IN_BLOCKMAP)) {
        int32_t bn = G(mo, MO_BNEXT), bp = G(mo, MO_BPREV);
        if (bn) S(bn, MO_BPREV, bp);
        if (bp) S(bp, MO_BNEXT, bn);
        else {
            // 05 §14.2: the cell is found from the object's current position and the current grid
            int bx = (G(mo, MO_X) - bmaporgx) >> MAPBLOCKSHIFT;
            int by = (G(mo, MO_Y) - bmaporgy) >> MAPBLOCKSHIFT;
            int32_t c = cell_index(bx, by);
            if (c >= 0) WR(BLOCKLINKS_BASE + c, bn);
        }
    }
    // the object's own link fields are left as they are (05 §2: a visit goes on with the follower)
}

// 05 §2: link at the FRONT of the sector list and of the cell list; store subsector and sector.
void P_SetThingPosition(int32_t mo) {
    int32_t ss = R_PointInSubsector(G(mo, MO_X), G(mo, MO_Y));
    int32_t sec = G(ss, SS_SECTOR);
    int32_t flags = G(mo, MO_FLAGS);
    S(mo, MO_SUBSEC, ss);
    S(mo, MO_SECTOR, sec);
    if (!(flags & MF_NOT_IN_SECTOR_LIST)) {
        int32_t head = G(sec, SEC_THINGLIST);
        S(mo, MO_SPREV, 0);
        S(mo, MO_SNEXT, head);
        if (head) S(head, MO_SPREV, mo);
        S(sec, SEC_THINGLIST, mo);
    }
    if (!(flags & MF_NOT_IN_BLOCKMAP)) {
        int bx = (G(mo, MO_X) - bmaporgx) >> MAPBLOCKSHIFT;
        int by = (G(mo, MO_Y) - bmaporgy) >> MAPBLOCKSHIFT;
        int32_t c = cell_index(bx, by);
        if (c >= 0) {
            int32_t head = RD(BLOCKLINKS_BASE + c);
            S(mo, MO_BPREV, 0);
            S(mo, MO_BNEXT, head);
            if (head) S(head, MO_BPREV, mo);
            WR(BLOCKLINKS_BASE + c, mo);
        } else {
            S(mo, MO_BNEXT, 0); S(mo, MO_BPREV, 0);   // outside the grid: in no cell
        }
    }
}

// 03 §2.10: signed 16-bit entry number i of the BLOCKMAP lump
int32_t P_BlockmapEntry(int32_t index) { return RS16(blockmap_ba + 2u * (uint32_t)index); }

// 05 §2 "lines of a cell": in list order, first entry included (line 0 bug kept), each line once
// per search (validcount).  Returns 0 if func stopped the search.
int P_BlockLinesIterator(int x, int y, int (*func)(int32_t line)) {
    if (x < 0 || y < 0 || x >= bmapwidth || y >= bmapheight) return 1;
    int32_t offset = (int32_t)y * bmapwidth + x;
    offset = P_BlockmapEntry(4 + offset);          // place in the list where the cell's list starts
    for (int32_t i = offset;; i++) {
        int32_t ln = P_BlockmapEntry(i);
        if (ln == -1) break;
        int32_t line = LINEP(ln);
        if (G(line, LN_VALID) == validcount) continue;
        S(line, LN_VALID, validcount);
        if (!func(line)) return 0;
    }
    return 1;
}

// 05 §2 "objects of a cell": the next object is read AFTER the current one was dealt with.
int P_BlockThingsIterator(int x, int y, int (*func)(int32_t mo)) {
    int32_t c = cell_index(x, y);
    if (c < 0) return 1;
    for (int32_t mo = RD(BLOCKLINKS_BASE + c); mo; mo = G(mo, MO_BNEXT))
        if (!func(mo)) return 0;
    return 1;
}

// ======================= 05 §7 traces =======================
// 05 §14.2: effects of the 131st.. crossing, at the moment it is found. kind: 1 line, 0 object.
static void intercept_overflow(int n, int kind, fixed_t frac) {
    int32_t lo = (int16_t)(frac & 0xffff), hi = (int16_t)(((uint32_t)frac >> 16) & 0xffff);
    int32_t p0 = PSTARTS_BASE, p1 = PSTARTS_BASE + 8, p2 = PSTARTS_BASE + 16, p3 = PSTARTS_BASE + 24;
    switch (n) {
    case 131: openbottom = kind; break;            // (upper edge: undefined value, left unchanged)
    case 143: bulletslope = kind; break;
    case 145: S(p0, ST_ANGLE, lo); S(p0, ST_TYPE, hi); S(p0, ST_OPTIONS, kind); S(p1, ST_X, 0); break;
    case 146: S(p1, ST_TYPE, lo); S(p1, ST_OPTIONS, hi); S(p2, ST_X, kind); S(p2, ST_Y, 0); break;
    case 147: S(p2, ST_OPTIONS, lo); S(p3, ST_X, hi); S(p3, ST_Y, kind); S(p3, ST_ANGLE, 0); break;
    case 148: bmapwidth = kind; break;
    case 149: bmaporgx = frac; bmaporgy = kind; break;
    case 150: bmapheight = frac; break;
    default: break;                                // 144th and all others: no defined effect
    }
}

static void add_intercept(fixed_t frac, int isaline, int32_t ptr) {
    if (intercept_n >= MAXINTERCEPTS_XM) I_Error("TODO(world): more than %d crossings on one trace", MAXINTERCEPTS_XM);
    int32_t ic = INTERCEPT_BASE + intercept_n * 4;
    S(ic, IC_FRAC, frac); S(ic, IC_ISALINE, isaline); S(ic, IC_PTR, ptr); S(ic, 3, 0);
    intercept_n++;
    if (intercept_n >= 131) intercept_overflow(intercept_n, isaline, frac);
}

// 05 §7.2 lines
static int PIT_AddLineIntercepts(int32_t line) {
    int s1, s2;
    if (trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 ||
        trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16) {
        // long trace: the line's points by the side of the trace (§1.2)
        s1 = P_PointOnDivlineSide(G(line, LN_V1X), G(line, LN_V1Y), &trace);
        s2 = P_PointOnDivlineSide(G(line, LN_V2X), G(line, LN_V2Y), &trace);
    } else {
        // short trace: the trace's ends by the side of the line (§1.1) -- original mistake kept
        s1 = P_PointOnLineSide(trace.x, trace.y, line);
        s2 = P_PointOnLineSide(trace.x + trace.dx, trace.y + trace.dy, line);
    }
    if (s1 == s2) return 1;
    divline_t dl; P_MakeDivline(line, &dl);
    fixed_t frac = P_InterceptVector(&trace, &dl);
    if (frac < 0) return 1;                        // behind the start: dropped
    add_intercept(frac, 1, line);
    return 1;
}

// 05 §7.2 objects
static int PIT_AddThingIntercepts(int32_t mo) {
    fixed_t x = G(mo, MO_X), y = G(mo, MO_Y), r = G(mo, MO_RADIUS);
    fixed_t x1, y1, x2, y2;
    int tracepositive = (trace.dx ^ trace.dy) > 0;   // same sign (0 positive) and not equal
    if (tracepositive) { x1 = x - r; y1 = y + r; x2 = x + r; y2 = y - r; }   // top left, bottom right
    else               { x1 = x - r; y1 = y - r; x2 = x + r; y2 = y + r; }   // bottom left, top right
    int s1 = P_PointOnDivlineSide(x1, y1, &trace);
    int s2 = P_PointOnDivlineSide(x2, y2, &trace);
    if (s1 == s2) return 1;
    divline_t dl; dl.x = x1; dl.y = y1; dl.dx = x2 - x1; dl.dy = y2 - y1;
    fixed_t frac = P_InterceptVector(&trace, &dl);
    if (frac < 0) return 1;
    add_intercept(frac, 0, mo);
    return 1;
}

// 05 §7.3: hand over by rising fraction, equal fractions in order of finding; none above maxfrac.
int P_TraverseIntercepts(int (*func)(int32_t ic), fixed_t maxfrac) {
    int count = intercept_n;
    int32_t in = 0;
    while (count--) {
        fixed_t dist = MAXINT;
        for (int i = 0; i < intercept_n; i++) {
            int32_t sc = INTERCEPT_BASE + i * 4;
            if (G(sc, IC_FRAC) < dist) { dist = G(sc, IC_FRAC); in = sc; }
        }
        if (dist > maxfrac) return 1;
        if (!func(in)) return 0;
        S(in, IC_FRAC, MAXINT);
    }
    return 1;
}

// 05 §7.1: walk through the grid, collect, then traverse.  Returns 0 if trav stopped it.
int P_PathTraverse(fixed_t x1, fixed_t y1, fixed_t x2, fixed_t y2, int flags, int (*trav)(int32_t ic)) {
    fixed_t xt1, yt1, xt2, yt2, xstep, ystep, partial, xintercept, yintercept;
    int mapx, mapy, mapxstep, mapystep;
    validcount++;
    intercept_n = 0;
    // start exactly on a border between columns/rows moves by 1 unit to higher x/y
    if (((x1 - bmaporgx) & (MAPBLOCKSIZE - 1)) == 0) x1 += FRACUNIT;
    if (((y1 - bmaporgy) & (MAPBLOCKSIZE - 1)) == 0) y1 += FRACUNIT;
    trace.x = x1; trace.y = y1; trace.dx = x2 - x1; trace.dy = y2 - y1;
    x1 -= bmaporgx; y1 -= bmaporgy;
    xt1 = x1 >> MAPBLOCKSHIFT; yt1 = y1 >> MAPBLOCKSHIFT;
    x2 -= bmaporgx; y2 -= bmaporgy;
    xt2 = x2 >> MAPBLOCKSHIFT; yt2 = y2 >> MAPBLOCKSHIFT;
    // row guide
    if (xt2 > xt1) {
        mapxstep = 1; partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        ystep = FixedDiv(y2 - y1, isize(x2 - x1));
    } else if (xt2 < xt1) {
        mapxstep = -1; partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        ystep = FixedDiv(y2 - y1, isize(x2 - x1));
    } else {
        mapxstep = 0; partial = FRACUNIT; ystep = 256 * FRACUNIT;
    }
    yintercept = (y1 >> MAPBTOFRAC) + FixedMul(partial, ystep);
    // column guide
    if (yt2 > yt1) {
        mapystep = 1; partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        xstep = FixedDiv(x2 - x1, isize(y2 - y1));
    } else if (yt2 < yt1) {
        mapystep = -1; partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        xstep = FixedDiv(x2 - x1, isize(y2 - y1));
    } else {
        mapystep = 0; partial = FRACUNIT; xstep = 256 * FRACUNIT;
    }
    xintercept = (x1 >> MAPBTOFRAC) + FixedMul(partial, xstep);
    mapx = xt1; mapy = yt1;
    for (int count = 0; count < 64; count++) {           // at most 64 steps
        if (flags & PT_ADDLINES)
            if (!P_BlockLinesIterator(mapx, mapy, PIT_AddLineIntercepts)) return 0;
        if (flags & PT_ADDTHINGS)
            if (!P_BlockThingsIterator(mapx, mapy, PIT_AddThingIntercepts)) return 0;
        if (mapx == xt2 && mapy == yt2) break;
        if ((yintercept >> FRACBITS) == mapy) { yintercept += ystep; mapx += mapxstep; }
        else if ((xintercept >> FRACBITS) == mapx) { xintercept += xstep; mapy += mapystep; }
        // otherwise stay: same cell again (lines not retested, objects collected again)
    }
    return P_TraverseIntercepts(trav, FRACUNIT);
}
