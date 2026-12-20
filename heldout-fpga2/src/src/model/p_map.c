// p_map.c -- ch 05: position check, moves, teleport placement, sliding, aiming, shots, use,
// blasts, squeeze check.  C reference model (testbench only). GPLv2.
//
// REGISTERS (globals defined here):
//   tmthing, tmflags, tmx, tmy, tmbbox[4], tmfloorz, tmceilingz, tmdropoff, ceilingline,
//   numspechit, floatok, crushchange, nofit, attackrange, linetarget, onground (game.h, 05 §0.2)
//   in_changesector      1 while P_ChangeSector runs (05 §14.1 13th/14th touched line)
//   slidemo, bestslidefrac, bestslideline, tmxmove, tmymove              (05 §6)
//   shootthing, shootz, la_damage, aimslope, aim_topslope, aim_bottomslope (05 §8, §9)
//   usething                                                             (05 §10)
//   bombspot, bombsource, bombdamage                                     (05 §11)
//   touched lines themselves: SPECHIT_BASE[0..63]
#include "game.h"

int32_t tmthing, tmflags, tmx, tmy;
fixed_t tmbbox[4];
fixed_t tmfloorz, tmceilingz, tmdropoff;
int32_t ceilingline;
int numspechit;
int floatok;
int crushchange, nofit;
fixed_t attackrange;
int32_t linetarget;
int onground;                    // 04 §9.4 "player on ground" (declared with the 05 §0.2 results; set by p_user.c)

static int in_changesector;
static int32_t slidemo, bestslideline;
static fixed_t bestslidefrac, tmxmove, tmymove;
static int32_t shootthing, la_damage;
static fixed_t shootz, aimslope, aim_topslope, aim_bottomslope;
static int32_t usething;
static int32_t bombspot, bombsource, bombdamage;

#define SPECHIT_XM 64            // XM capacity of the touched-line list (layout.vh)
#define S_CRUSHED_REMAINS 895    // state `crushed remains`

static inline int32_t isize(int32_t v) { return v < 0 ? (int32_t)(0u - (uint32_t)v) : v; }

// ======================= 05 §3 position check =======================

// 05 §3.2 touching another object.  Returns 1 = go on, 0 = blocked.
static int PIT_CheckThing(int32_t thing) {
    int32_t tflags = G(thing, MO_FLAGS);
    if (!(tflags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE))) return 1;
    fixed_t blockdist = G(thing, MO_RADIUS) + G(tmthing, MO_RADIUS);
    if (isize(G(thing, MO_X) - tmx) >= blockdist || isize(G(thing, MO_Y) - tmy) >= blockdist) return 1;
    if (thing == tmthing) return 1;

    // charging lost soul
    if (G(tmthing, MO_FLAGS) & MF_CHARGING) {
        int damage = ((P_Random() % 8) + 1) * mobjinfo[G(tmthing, MO_TYPE)][MI_DAMAGE];
        P_DamageMobj(thing, tmthing, tmthing, damage);
        // tmthing may now be a woken victim that took a step (§0.2): original mistake kept
        S(tmthing, MO_FLAGS, G(tmthing, MO_FLAGS) & ~MF_CHARGING);
        S(tmthing, MO_MOMX, 0); S(tmthing, MO_MOMY, 0); S(tmthing, MO_MOMZ, 0);
        P_SetMobjState(tmthing, mobjinfo[G(tmthing, MO_TYPE)][MI_FIRST_STATE]);
        return 0;
    }

    // missile
    if (G(tmthing, MO_FLAGS) & MF_MISSILE) {
        if (G(tmthing, MO_Z) > G(thing, MO_Z) + G(thing, MO_HEIGHT)) return 1;      // overhead
        if (G(tmthing, MO_Z) + G(tmthing, MO_HEIGHT) < G(thing, MO_Z)) return 1;    // underneath
        int32_t src = G(tmthing, MO_TARGET);
        if (src) {
            int st = G(src, MO_TYPE), tt = G(thing, MO_TYPE);
            if (st == tt || (st == MT_HELL_KNIGHT && tt == MT_BARON) || (st == MT_BARON && tt == MT_HELL_KNIGHT)) {
                if (thing == src) return 1;            // don't hit the shooter
                if (tt != MT_PLAYER) return 0;         // same kind: blocked, no damage, no draw
                // (infighting patch, ch 15 Misc, not used by the Freedoom files: not modelled)
            }
        }
        if (!(tflags & MF_SHOOTABLE)) return !(tflags & MF_SOLID);
        int damage = ((P_Random() % 8) + 1) * mobjinfo[G(tmthing, MO_TYPE)][MI_DAMAGE];
        P_DamageMobj(thing, tmthing, G(tmthing, MO_TARGET), damage);
        return 0;
    }

    // pickup
    if (tflags & MF_PICKUP) {
        int solid = tflags & MF_SOLID;
        if (tmflags & MF_PICKS_UP_ITEMS) P_TouchSpecialThing(thing, tmthing);   // flags at check start
        return !solid;
    }
    return !(tflags & MF_SOLID);
}

// 05 §14.1: the 9th.. touched line overwrites other values
static void spechit_overflow(int n, int32_t line) {      // n = 1-based number of the touched line
    int32_t v = (int32_t)(0x01C09C98u + 62u * (uint32_t)G(line, LN_INDEX));
    switch (n) {
    case 9:  tmbbox[BOXTOP] = v; break;
    case 10: tmbbox[BOXBOTTOM] = v; break;
    case 11: tmbbox[BOXLEFT] = v; break;
    case 12: tmbbox[BOXRIGHT] = v; break;
    case 13: if (in_changesector) crushchange = 1; break;   // the movement crushes from now on
    case 14: if (in_changesector) nofit = 0; break;         // "doesn't fit" found so far is forgotten
    default: break;
    }
}

// 05 §3.3 touching a line.  Returns 1 = go on, 0 = blocked.
static int PIT_CheckLine(int32_t ld) {
    if (tmbbox[BOXRIGHT] <= G(ld, LN_BBOX_L) || tmbbox[BOXLEFT] >= G(ld, LN_BBOX_R) ||
        tmbbox[BOXTOP] <= G(ld, LN_BBOX_B) || tmbbox[BOXBOTTOM] >= G(ld, LN_BBOX_T))
        return 1;
    if (P_BoxOnLineSide(tmbbox, ld) != -1) return 1;
    // 1. without a back side it blocks
    if (G(ld, LN_SIDENUM1) == -1) return 0;
    // 2. blocking flags, not for missiles
    if (!(G(tmthing, MO_FLAGS) & MF_MISSILE)) {
        if (G(ld, LN_FLAGS) & 1) return 0;
        if (!G(tmthing, MO_PLAYER) && (G(ld, LN_FLAGS) & 2)) return 0;
    }
    // 3. opening adjusts the found heights
    P_LineOpening(ld);
    if (opentop < tmceilingz) { tmceilingz = opentop; ceilingline = ld; }
    if (openbottom > tmfloorz) tmfloorz = openbottom;
    if (lowfloor < tmdropoff) tmdropoff = lowfloor;
    // 4. touched special line
    if (G(ld, LN_SPECIAL)) {
        if (numspechit < 0 || numspechit >= SPECHIT_XM) I_Error("TODO(world): touched line list index %d", numspechit);
        WR(SPECHIT_BASE + numspechit, ld);
        numspechit++;
        if (numspechit > 8) spechit_overflow(numspechit, ld);
    }
    return 1;
}

// 05 §3.1
int P_CheckPosition(int32_t mo, fixed_t x, fixed_t y) {
    int xl, xh, yl, yh, bx, by;
    tmthing = mo;
    tmflags = G(mo, MO_FLAGS);
    tmx = x; tmy = y;
    fixed_t r = G(mo, MO_RADIUS);
    tmbbox[BOXTOP] = y + r; tmbbox[BOXBOTTOM] = y - r;
    tmbbox[BOXRIGHT] = x + r; tmbbox[BOXLEFT] = x - r;
    int32_t sec = G(R_PointInSubsector(x, y), SS_SECTOR);
    ceilingline = 0;
    tmfloorz = tmdropoff = G(sec, SEC_FLOORH);
    tmceilingz = G(sec, SEC_CEILH);
    validcount++;
    numspechit = 0;
    if (tmflags & MF_NO_CLIPPING) return 1;           // step 2
    // step 3: objects, square widened by 32 units; columns outer, rows inner
    xl = (tmbbox[BOXLEFT] - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
    xh = (tmbbox[BOXRIGHT] - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
    yl = (tmbbox[BOXBOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
    yh = (tmbbox[BOXTOP] - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
    for (bx = xl; bx <= xh; bx++)
        for (by = yl; by <= yh; by++)
            if (!P_BlockThingsIterator(bx, by, PIT_CheckThing)) return 0;
    // step 4: lines of the square itself
    xl = (tmbbox[BOXLEFT] - bmaporgx) >> MAPBLOCKSHIFT;
    xh = (tmbbox[BOXRIGHT] - bmaporgx) >> MAPBLOCKSHIFT;
    yl = (tmbbox[BOXBOTTOM] - bmaporgy) >> MAPBLOCKSHIFT;
    yh = (tmbbox[BOXTOP] - bmaporgy) >> MAPBLOCKSHIFT;
    for (bx = xl; bx <= xh; bx++)
        for (by = yl; by <= yh; by++)
            if (!P_BlockLinesIterator(bx, by, PIT_CheckLine)) return 0;
    return 1;
}

// ======================= 05 §4 moving =======================
int P_TryMove(int32_t mo, fixed_t x, fixed_t y) {
    int32_t flags;
    floatok = 0;                                              // 4.1 step 1
    if (!P_CheckPosition(mo, x, y)) return 0;                 // step 2
    flags = G(mo, MO_FLAGS);
    if (!(flags & MF_NO_CLIPPING)) {                          // step 3
        fixed_t h = G(mo, MO_HEIGHT), z = G(mo, MO_Z);
        if (tmceilingz - tmfloorz < h) return 0;              // step 4
        floatok = 1;                                          // step 5
        if (!(flags & MF_TELEPORTING) && tmceilingz - z < h) return 0;            // step 6
        if (!(flags & MF_TELEPORTING) && tmfloorz - z > 24 * FRACUNIT) return 0;  // step 7
        if (!(flags & (MF_CROSSES_LEDGES | MF_FLOATS)) && tmfloorz - tmdropoff > 24 * FRACUNIT) return 0;  // step 8
    }
    // 4.2 the move
    P_UnsetThingPosition(mo);
    fixed_t oldx = G(mo, MO_X), oldy = G(mo, MO_Y);
    S(mo, MO_FLOORZ, tmfloorz);
    S(mo, MO_CEILZ, tmceilingz);
    S(mo, MO_X, x); S(mo, MO_Y, y);
    P_SetThingPosition(mo);
    // 4.3 crossing lines, from the last touched to the first; the count ends at -1
    if (!(G(mo, MO_FLAGS) & (MF_TELEPORTING | MF_NO_CLIPPING))) {
        for (;;) {
            int n = numspechit;
            numspechit = n - 1;
            if (n == 0) break;
            if (n < 0) I_Error("P_TryMove: touched line count %d", n);   // not reachable by the rules
            int32_t ld = RD(SPECHIT_BASE + numspechit);
            int side = P_PointOnLineSide(G(mo, MO_X), G(mo, MO_Y), ld);
            int oldside = P_PointOnLineSide(oldx, oldy, ld);
            if (side != oldside && G(ld, LN_SPECIAL))
                P_CrossSpecialLine(ld, oldside, mo);
        }
    }
    return 1;
}

// ======================= 05 §5 teleport placement =======================
static int PIT_StompThing(int32_t thing) {
    if (!(G(thing, MO_FLAGS) & MF_SHOOTABLE)) return 1;
    fixed_t blockdist = G(thing, MO_RADIUS) + G(tmthing, MO_RADIUS);
    if (isize(G(thing, MO_X) - tmx) >= blockdist || isize(G(thing, MO_Y) - tmy) >= blockdist) return 1;
    if (thing == tmthing) return 1;
    if (!G(tmthing, MO_PLAYER) && gamemap != 30) return 0;    // map 30 counts in every game
    P_DamageMobj(thing, tmthing, tmthing, 10000);
    return 1;
}

int P_TeleportMove(int32_t mo, fixed_t x, fixed_t y) {
    // step 1 = step 1 of 05 §3.1
    tmthing = mo;
    tmflags = G(mo, MO_FLAGS);
    tmx = x; tmy = y;
    fixed_t r = G(mo, MO_RADIUS);
    tmbbox[BOXTOP] = y + r; tmbbox[BOXBOTTOM] = y - r;
    tmbbox[BOXRIGHT] = x + r; tmbbox[BOXLEFT] = x - r;
    int32_t sec = G(R_PointInSubsector(x, y), SS_SECTOR);
    ceilingline = 0;
    tmfloorz = tmdropoff = G(sec, SEC_FLOORH);
    tmceilingz = G(sec, SEC_CEILH);
    validcount++;
    numspechit = 0;
    // step 2
    int xl = (tmbbox[BOXLEFT] - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
    int xh = (tmbbox[BOXRIGHT] - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
    int yl = (tmbbox[BOXBOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
    int yh = (tmbbox[BOXTOP] - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
    for (int bx = xl; bx <= xh; bx++)
        for (int by = yl; by <= yh; by++)
            if (!P_BlockThingsIterator(bx, by, PIT_StompThing)) return 0;
    // step 3
    P_UnsetThingPosition(mo);
    S(mo, MO_FLOORZ, tmfloorz);
    S(mo, MO_CEILZ, tmceilingz);
    S(mo, MO_X, x); S(mo, MO_Y, y);
    P_SetThingPosition(mo);
    return 1;
}

// ======================= 05 §6 sliding =======================
static int PTR_SlideTraverse(int32_t in) {
    if (!G(in, IC_ISALINE)) I_Error("PTR_SlideTraverse: not a line?");
    int32_t li = G(in, IC_PTR);
    if (!(G(li, LN_FLAGS) & 4)) {
        if (P_PointOnLineSide(G(slidemo, MO_X), G(slidemo, MO_Y), li)) return 1;   // seen from the back: ignored
        goto isblocking;
    }
    P_LineOpening(li);
    if (openrange < G(slidemo, MO_HEIGHT)) goto isblocking;
    if (opentop - G(slidemo, MO_Z) < G(slidemo, MO_HEIGHT)) goto isblocking;
    if (openbottom - G(slidemo, MO_Z) > 24 * FRACUNIT) goto isblocking;
    return 1;
isblocking:
    if (G(in, IC_FRAC) < bestslidefrac) {                  // earlier trace wins on equal fractions
        bestslidefrac = G(in, IC_FRAC);
        bestslideline = li;
    }
    return 0;
}

// 05 §6 step 5: turn the rest along the wall
static void P_HitSlideLine(int32_t ld) {
    int slope = G(ld, LN_SLOPE);
    if (slope == 0) { tmymove = 0; return; }               // horizontal
    if (slope == 1) { tmxmove = 0; return; }               // vertical
    int side = P_PointOnLineSide(G(slidemo, MO_X), G(slidemo, MO_Y), ld);
    angle_t lineangle = R_PointToAngle2(0, 0, G(ld, LN_DX), G(ld, LN_DY));
    if (side == 1) lineangle += ANG180;
    angle_t moveangle = R_PointToAngle2(0, 0, tmxmove, tmymove);
    angle_t deltaangle = moveangle - lineangle;
    if (deltaangle > ANG180) deltaangle += ANG180;
    lineangle >>= ANGLETOFINESHIFT;
    deltaangle >>= ANGLETOFINESHIFT;
    fixed_t movelen = P_AproxDistance(tmxmove, tmymove);
    fixed_t newlen = FixedMul(movelen, finecosine(deltaangle));
    tmxmove = FixedMul(newlen, finecosine(lineangle));
    tmymove = FixedMul(newlen, finesine(lineangle));
}

static void stairstep(int32_t mo) {
    // try the full momentum y only, then x only
    if (!P_TryMove(mo, G(mo, MO_X), G(mo, MO_Y) + G(mo, MO_MOMY)))
        P_TryMove(mo, G(mo, MO_X) + G(mo, MO_MOMX), G(mo, MO_Y));
}

void P_SlideMove(int32_t mo) {
    int hitcount = 0;
    slidemo = mo;
    for (;;) {
        if (++hitcount == 3) { stairstep(mo); return; }      // after the second failed try
        fixed_t r = G(mo, MO_RADIUS), x = G(mo, MO_X), y = G(mo, MO_Y);
        fixed_t leadx, leady, trailx, traily;
        // step 1: leading edge = high one if momentum > 0, otherwise the low one
        if (G(mo, MO_MOMX) > 0) { leadx = x + r; trailx = x - r; } else { leadx = x - r; trailx = x + r; }
        if (G(mo, MO_MOMY) > 0) { leady = y + r; traily = y - r; } else { leady = y - r; traily = y + r; }
        bestslidefrac = FRACUNIT + 1;
        P_PathTraverse(leadx, leady, leadx + G(mo, MO_MOMX), leady + G(mo, MO_MOMY), PT_ADDLINES, PTR_SlideTraverse);
        P_PathTraverse(trailx, leady, trailx + G(mo, MO_MOMX), leady + G(mo, MO_MOMY), PT_ADDLINES, PTR_SlideTraverse);
        P_PathTraverse(leadx, traily, leadx + G(mo, MO_MOMX), traily + G(mo, MO_MOMY), PT_ADDLINES, PTR_SlideTraverse);
        // step 2
        if (bestslidefrac == FRACUNIT + 1) { stairstep(mo); return; }
        // step 3: move up to the wall
        bestslidefrac -= 0x800;
        if (bestslidefrac > 0) {
            fixed_t newx = FixedMul(G(mo, MO_MOMX), bestslidefrac);
            fixed_t newy = FixedMul(G(mo, MO_MOMY), bestslidefrac);
            if (!P_TryMove(mo, G(mo, MO_X) + newx, G(mo, MO_Y) + newy)) { stairstep(mo); return; }
        }
        // step 4: remainder = 65536 - original fraction
        bestslidefrac = FRACUNIT - (bestslidefrac + 0x800);
        if (bestslidefrac > FRACUNIT) bestslidefrac = FRACUNIT;   // (never true: fractions are >= 0)
        if (bestslidefrac <= 0) return;
        // step 5
        tmxmove = FixedMul(G(mo, MO_MOMX), bestslidefrac);
        tmymove = FixedMul(G(mo, MO_MOMY), bestslidefrac);
        P_HitSlideLine(bestslideline);
        // step 6
        S(mo, MO_MOMX, tmxmove);
        S(mo, MO_MOMY, tmymove);
        if (P_TryMove(mo, G(mo, MO_X) + tmxmove, G(mo, MO_Y) + tmymove)) return;
        // step 7: retry
    }
}

// ======================= 05 §8 aiming =======================
static int PTR_AimTraverse(int32_t in) {
    fixed_t slope, dist;
    if (G(in, IC_ISALINE)) {
        int32_t li = G(in, IC_PTR);
        if (!(G(li, LN_FLAGS) & 4)) return 0;               // not two-sided: stops
        P_LineOpening(li);
        if (openbottom >= opentop) return 0;
        dist = FixedMul(attackrange, G(in, IC_FRAC));
        int32_t front = G(li, LN_FRONTSEC), back = G(li, LN_BACKSEC);
        // a two-sided line without a back side: last opening, treated as if both heights differ
        if (!back || G(front, SEC_FLOORH) != G(back, SEC_FLOORH)) {
            slope = FixedDiv(openbottom - shootz, dist);
            if (slope > aim_bottomslope) aim_bottomslope = slope;
        }
        if (!back || G(front, SEC_CEILH) != G(back, SEC_CEILH)) {
            slope = FixedDiv(opentop - shootz, dist);
            if (slope < aim_topslope) aim_topslope = slope;
        }
        if (aim_topslope <= aim_bottomslope) return 0;
        return 1;
    }
    int32_t th = G(in, IC_PTR);
    if (th == shootthing) return 1;
    if (!(G(th, MO_FLAGS) & MF_SHOOTABLE)) return 1;
    dist = FixedMul(attackrange, G(in, IC_FRAC));
    fixed_t thingtopslope = FixedDiv(G(th, MO_Z) + G(th, MO_HEIGHT) - shootz, dist);
    if (thingtopslope < aim_bottomslope) return 1;
    fixed_t thingbottomslope = FixedDiv(G(th, MO_Z) - shootz, dist);
    if (thingbottomslope > aim_topslope) return 1;
    if (thingtopslope > aim_topslope) thingtopslope = aim_topslope;
    if (thingbottomslope < aim_bottomslope) thingbottomslope = aim_bottomslope;
    aimslope = (thingtopslope + thingbottomslope) / 2;      // toward zero
    linetarget = th;
    return 0;
}

// shooter values; "an aim without a shooter acts as an object of height 0 at 0,0,0"
static void shooter_origin(int32_t t1, fixed_t *x, fixed_t *y) {
    *x = t1 ? G(t1, MO_X) : 0; *y = t1 ? G(t1, MO_Y) : 0;
    fixed_t z = t1 ? G(t1, MO_Z) : 0, h = t1 ? G(t1, MO_HEIGHT) : 0;
    shootz = z + (h >> 1) + 8 * FRACUNIT;
}

fixed_t P_AimLineAttack(int32_t t1, angle_t angle, fixed_t distance) {
    fixed_t x, y;
    angle >>= ANGLETOFINESHIFT;
    shootthing = t1;
    shooter_origin(t1, &x, &y);
    // plain whole-number multiplication (wraps)
    fixed_t x2 = x + (int32_t)((uint32_t)(distance >> FRACBITS) * (uint32_t)finecosine(angle));
    fixed_t y2 = y + (int32_t)((uint32_t)(distance >> FRACBITS) * (uint32_t)finesine(angle));
    aim_topslope = 100 * FRACUNIT / 160;          // 40960
    aim_bottomslope = -100 * FRACUNIT / 160;
    attackrange = distance;
    linetarget = 0;
    P_PathTraverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, PTR_AimTraverse);
    if (linetarget) return aimslope;
    return 0;
}

// ======================= 05 §9 shots =======================
static int PTR_ShootTraverse(int32_t in) {
    fixed_t frac, x, y, z, slope, dist;
    if (G(in, IC_ISALINE)) {
        int32_t li = G(in, IC_PTR);
        if (G(li, LN_SPECIAL)) P_ShootSpecialLine(shootthing, li);   // step 1, for every line reached
        if (!(G(li, LN_FLAGS) & 4)) goto hitline;
        P_LineOpening(li);
        dist = FixedMul(attackrange, G(in, IC_FRAC));
        {
            int32_t front = G(li, LN_FRONTSEC), back = G(li, LN_BACKSEC);
            // two-sided without back side: last opening, both comparisons made
            if (!back || G(front, SEC_FLOORH) != G(back, SEC_FLOORH)) {
                slope = FixedDiv(openbottom - shootz, dist);
                if (slope > aimslope) goto hitline;
            }
            if (!back || G(front, SEC_CEILH) != G(back, SEC_CEILH)) {
                slope = FixedDiv(opentop - shootz, dist);
                if (slope < aimslope) goto hitline;
            }
        }
        return 1;                                         // flies on
    hitline:
        frac = G(in, IC_FRAC) - FixedDiv(4 * FRACUNIT, attackrange);
        x = trace.x + FixedMul(trace.dx, frac);
        y = trace.y + FixedMul(trace.dy, frac);
        z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange));
        {
            int32_t front = G(li, LN_FRONTSEC), back = G(li, LN_BACKSEC);
            if (G(front, SEC_CEILPIC) == skyflatnum) {
                if (z > G(front, SEC_CEILH)) return 0;               // above the sky: no puff
                if (back && G(back, SEC_CEILPIC) == skyflatnum) return 0;
            }
        }
        P_SpawnPuff(x, y, z);
        return 0;
    }
    int32_t th = G(in, IC_PTR);
    if (th == shootthing) return 1;
    if (!(G(th, MO_FLAGS) & MF_SHOOTABLE)) return 1;
    dist = FixedMul(attackrange, G(in, IC_FRAC));
    fixed_t thingtopslope = FixedDiv(G(th, MO_Z) + G(th, MO_HEIGHT) - shootz, dist);
    if (thingtopslope < aimslope) return 1;
    fixed_t thingbottomslope = FixedDiv(G(th, MO_Z) - shootz, dist);
    if (thingbottomslope > aimslope) return 1;
    frac = G(in, IC_FRAC) - FixedDiv(10 * FRACUNIT, attackrange);
    x = trace.x + FixedMul(trace.dx, frac);
    y = trace.y + FixedMul(trace.dy, frac);
    z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange));
    if (G(th, MO_FLAGS) & MF_NO_BLOOD) P_SpawnPuff(x, y, z);
    else P_SpawnBlood(x, y, z, la_damage);
    if (la_damage) P_DamageMobj(th, shootthing, shootthing, la_damage);
    return 0;
}

void P_LineAttack(int32_t t1, angle_t angle, fixed_t distance, fixed_t slope, int damage) {
    fixed_t x, y;
    angle >>= ANGLETOFINESHIFT;
    shootthing = t1;
    la_damage = damage;
    shooter_origin(t1, &x, &y);
    fixed_t x2 = x + (int32_t)((uint32_t)(distance >> FRACBITS) * (uint32_t)finecosine(angle));
    fixed_t y2 = y + (int32_t)((uint32_t)(distance >> FRACBITS) * (uint32_t)finesine(angle));
    attackrange = distance;
    aimslope = slope;
    P_PathTraverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, PTR_ShootTraverse);
}

// ======================= 05 §10 using =======================
static int PTR_UseTraverse(int32_t in) {
    int32_t li = G(in, IC_PTR);
    if (!G(li, LN_SPECIAL)) {
        P_LineOpening(li);
        if (openrange <= 0) {
            S_StartSound(usething, SFX_NOWAY);
            return 0;
        }
        return 1;                       // goes on, also through a too small opening
    }
    int side = 0;
    if (P_PointOnLineSide(G(usething, MO_X), G(usething, MO_Y), li) == 1) side = 1;
    P_UseSpecialLine(usething, li, side);
    return 0;                           // stops whether the use had an effect or not
}

void P_UseLines(int32_t player) {
    usething = G(player, P_MO);
    angle_t angle = (uint32_t)G(usething, MO_ANGLE) >> ANGLETOFINESHIFT;
    fixed_t x1 = G(usething, MO_X), y1 = G(usething, MO_Y);
    fixed_t x2 = x1 + 64 * finecosine(angle);             // (64 units in whole units) x table entry
    fixed_t y2 = y1 + 64 * finesine(angle);
    P_PathTraverse(x1, y1, x2, y2, PT_ADDLINES, PTR_UseTraverse);
}

// ======================= 05 §11 blasts =======================
static int PIT_RadiusAttack(int32_t thing) {
    if (!(G(thing, MO_FLAGS) & MF_SHOOTABLE)) return 1;
    int t = G(thing, MO_TYPE);
    if (t == MT_CYBERDEMON || t == MT_SPIDER_MASTERMIND) return 1;
    fixed_t dx = isize(G(thing, MO_X) - G(bombspot, MO_X));
    fixed_t dy = isize(G(thing, MO_Y) - G(bombspot, MO_Y));
    fixed_t dist = dx > dy ? dx : dy;
    dist = (dist - G(thing, MO_RADIUS)) >> FRACBITS;
    if (dist < 0) dist = 0;
    if (dist >= bombdamage) return 1;
    if (P_CheckSight(thing, bombspot))                     // the object must see the explosion
        P_DamageMobj(thing, bombspot, bombsource, bombdamage - dist);
    return 1;
}

void P_RadiusAttack(int32_t spot, int32_t source, int damage) {
    fixed_t dist = (fixed_t)((uint32_t)damage << FRACBITS);   // no margin for the victims' size (13 #6)
    int yh = (G(spot, MO_Y) + dist - bmaporgy) >> MAPBLOCKSHIFT;
    int yl = (G(spot, MO_Y) - dist - bmaporgy) >> MAPBLOCKSHIFT;
    int xh = (G(spot, MO_X) + dist - bmaporgx) >> MAPBLOCKSHIFT;
    int xl = (G(spot, MO_X) - dist - bmaporgx) >> MAPBLOCKSHIFT;
    bombspot = spot; bombsource = source; bombdamage = damage;
    for (int y = yl; y <= yh; y++)                         // rows outer, columns inner
        for (int x = xl; x <= xh; x++)
            P_BlockThingsIterator(x, y, PIT_RadiusAttack);
}

// ======================= 05 §12 floors and ceilings that move =======================
// steps 1..3; returns 1 if it fits
int P_ThingHeightClip(int32_t thing) {
    int onfloor = G(thing, MO_Z) == G(thing, MO_FLOORZ);
    P_CheckPosition(thing, G(thing, MO_X), G(thing, MO_Y));  // result ignored, side effects kept
    S(thing, MO_FLOORZ, tmfloorz);
    S(thing, MO_CEILZ, tmceilingz);
    if (onfloor) S(thing, MO_Z, G(thing, MO_FLOORZ));
    else if (G(thing, MO_Z) + G(thing, MO_HEIGHT) > G(thing, MO_CEILZ))
        S(thing, MO_Z, G(thing, MO_CEILZ) - G(thing, MO_HEIGHT));
    if (G(thing, MO_CEILZ) - G(thing, MO_FLOORZ) < G(thing, MO_HEIGHT)) return 0;
    return 1;
}

static int PIT_ChangeSector(int32_t thing) {
    if (P_ThingHeightClip(thing)) return 1;                  // step 3
    if (G(thing, MO_HEALTH) <= 0) {                          // step 4: squashed
        P_SetMobjState(thing, S_CRUSHED_REMAINS);
        S(thing, MO_FLAGS, G(thing, MO_FLAGS) & ~MF_SOLID);
        S(thing, MO_HEIGHT, 0);
        S(thing, MO_RADIUS, 0);
        return 1;
    }
    if (G(thing, MO_FLAGS) & MF_DROPPED) { P_RemoveMobj(thing); return 1; }   // step 5
    if (!(G(thing, MO_FLAGS) & MF_SHOOTABLE)) return 1;                       // step 6
    nofit = 1;                                                                 // step 7
    if (crushchange && !(leveltime & 3)) {
        P_DamageMobj(thing, 0, 0, 10);
        int32_t mo = P_SpawnMobj(G(thing, MO_X), G(thing, MO_Y), G(thing, MO_Z) + G(thing, MO_HEIGHT) / 2, MT_BLOOD);
        int a = P_Random(); int b = P_Random();
        S(mo, MO_MOMX, (a - b) * 4096);   // spread 12
        a = P_Random(); b = P_Random();
        S(mo, MO_MOMY, (a - b) * 4096);
    }
    return 1;
}

int P_ChangeSector(int32_t sector, int crunch) {
    int saved = in_changesector;
    nofit = 0;
    crushchange = crunch;
    in_changesector = 1;
    // columns outer, rows inner, over the sector's block range (03 §2.8)
    for (int x = G(sector, SEC_BBOX_L); x <= G(sector, SEC_BBOX_R); x++)
        for (int y = G(sector, SEC_BBOX_B); y <= G(sector, SEC_BBOX_T); y++)
            P_BlockThingsIterator(x, y, PIT_ChangeSector);
    in_changesector = saved;
    return nofit;
}
