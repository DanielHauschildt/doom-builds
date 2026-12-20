#include <stdlib.h>
#include <stdio.h>
// p_floor.c -- chapter 08 §5.1 (moving a plane), §6 (floors, stairs, donut).
// C reference model (testbench only).  GPLv2.
//
// REGISTERS: none
#include "game.h"

#define FLOORSPEED FRACUNIT

static inline fixed_t addw(fixed_t a, fixed_t b) { return (int32_t)((uint32_t)a + (uint32_t)b); }  // wraparound
static inline fixed_t subw(fixed_t a, fixed_t b) { return (int32_t)((uint32_t)a - (uint32_t)b); }

// ======================= §5.1 moving a floor or ceiling =======================
// floorOrCeiling: 0 floor, 1 ceiling.  Returns MP_OK (moved), MP_CRUSHED (blocked), MP_PASTDEST (arrived).
int T_MovePlane(int32_t sector, fixed_t speed, fixed_t dest, int crush, int floorOrCeiling, int direction) {
    int fld = floorOrCeiling ? SEC_CEILH : SEC_FLOORH;
    fixed_t last = G(sector, fld);
    if (direction == -1) {
        fixed_t next = subw(last, speed);
        if (next < dest) {                                    // last step: beyond the goal
            S(sector, fld, dest);
            if (P_ChangeSector(sector, crush)) {              // doesn't fit: back, second check
                S(sector, fld, last);
                P_ChangeSector(sector, crush);
            }
            return MP_PASTDEST;
        }
        S(sector, fld, next);                                 // normal step
        if (P_ChangeSector(sector, crush)) {
            if (floorOrCeiling && crush == 1) return MP_CRUSHED;  // ceiling down, crushing exactly 1: stays
            S(sector, fld, last);                             // floor down / ceiling down: back
            P_ChangeSector(sector, crush);
            return MP_CRUSHED;
        }
    } else if (direction == 1) {
        fixed_t next = addw(last, speed);
        if (next > dest) {                                    // last step
            S(sector, fld, dest);
            if (P_ChangeSector(sector, crush)) {
                S(sector, fld, last);
                P_ChangeSector(sector, crush);
            }
            return MP_PASTDEST;
        }
        S(sector, fld, next);
        int nofit = P_ChangeSector(sector, crush);
        if (nofit && !floorOrCeiling) {                       // floor going up
            if (crush == 1) return MP_CRUSHED;                // crushing exactly 1: new height stays
            S(sector, fld, last);
            P_ChangeSector(sector, crush);
            return MP_CRUSHED;
        }
        // ceiling going up: the new height stays, result moved
    }
    return MP_OK;
}

// ======================= §6.1 a floor's turn =======================
void T_MoveFloor(int32_t fl) {
    int32_t sec = G(fl, MV_SECTOR);
    int dir = G(fl, MV_DIR);
    int res = T_MovePlane(sec, G(fl, MV_SPEED), G(fl, FL_DEST), G(fl, FL_CRUSH), 0, dir);   // step 1
    if (!(leveltime & 7)) S_StartSound(sec, SFX_STNMOV);                                  // step 2
    if (res == MP_PASTDEST) {                                                              // step 3
        S(sec, SEC_SPECDATA, 0);
        if (dir == 1) {
            if (G(fl, MV_TYPE) == FLOOR_DONUT_RAISE) {
                S(sec, SEC_SPECIAL, G(fl, FL_NEWSPECIAL));
                S(sec, SEC_FLOORPIC, G(fl, FL_TEXTURE));
            }
        } else if (dir == -1) {
            if (G(fl, MV_TYPE) == FLOOR_LOWER_AND_CHANGE) {
                S(sec, SEC_SPECIAL, G(fl, FL_NEWSPECIAL));
                S(sec, SEC_FLOORPIC, G(fl, FL_TEXTURE));
            }
        }
        P_RemoveThinker(fl);
        S_StartSound(sec, SFX_PSTOP);
    }
}

// §6.2 shortest lower texture of the sector's two-sided lines (both sides; texture 0 counts).
static fixed_t shortest_lower_texture(int32_t sec) {
    fixed_t minsize = MAXINT;
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t ln = P_SectorLine(sec, i);
        if (!(G(ln, LN_FLAGS) & ML_TWOSIDED)) continue;
        for (int s = 0; s < 2; s++) {
            int32_t side = G(ln, s ? LN_SIDE1 : LN_SIDE0);
            if (!side) continue;      // NOTES: flagged two-sided without a back side: skipped
            fixed_t h = R_TextureHeight(G(side, SD_BOTTEX));
            if (h < minsize) minsize = h;
        }
    }
    return minsize;
}

// §6.2 lower to lowest and change: search for the sector to copy from, with the line-count
// mistake (decision #32): the bound is the line count of the sector looked at last, the index
// runs through the moving sector's list and on into the following sectors' lists.
static void lower_and_change_search(int32_t fl, int32_t sec, fixed_t dest) {
    int32_t base = G(sec, SEC_LINES);
    int32_t end = LINELIST_BASE + linelist_total;        // stops after the last list of the map
    int32_t cur = sec;                                    // whose line count bounds the loop
    for (int i = 0; i < G(cur, SEC_LINECOUNT) && base + i < end; i++) {
        int32_t ln = RD(base + i);
        if (!(G(ln, LN_FLAGS) & ML_TWOSIDED)) continue;
        int32_t other = (G(ln, LN_FRONTSEC) == sec) ? G(ln, LN_BACKSEC) : G(ln, LN_FRONTSEC);
        if (!other) continue;     // NOTES: flagged two-sided without a back side: skipped
        cur = other;
        if (G(other, SEC_FLOORH) == dest) {
            S(fl, FL_TEXTURE, G(other, SEC_FLOORPIC));
            S(fl, FL_NEWSPECIAL, G(other, SEC_SPECIAL));
            break;
        }
    }
}

// ======================= §6.2 floor types =======================
static int do_floor(int tag, int32_t line, int floortype) {
    int rtn = 0;
    int secnum = -1;
    while ((secnum = P_FindSectorFromTag(tag, secnum)) >= 0) {
        int32_t sec = SECP(secnum);
        if (G(sec, SEC_SPECDATA)) continue;          // §6.2: only sectors without an attached mover
        rtn = 1;
        int32_t fl = P_NewMover(TK_FLOOR, sec);
        S(sec, SEC_SPECDATA, fl);
        S(fl, MV_TYPE, floortype);
        S(fl, FL_CRUSH, 0);
        fixed_t own = G(sec, SEC_FLOORH);
        switch (floortype) {
        case FLOOR_LOWER:
            S(fl, MV_DIR, -1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, P_FindHighestFloorSurrounding(sec));
            break;
        case FLOOR_LOWER_TO_LOWEST:
            S(fl, MV_DIR, -1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, P_FindLowestFloorSurrounding(sec));
            break;
        case FLOOR_TURBO_LOWER: {
            S(fl, MV_DIR, -1); S(fl, MV_SPEED, FLOORSPEED * 4);
            fixed_t d = P_FindHighestFloorSurrounding(sec);
            if (d != own) d = addw(d, 8 * FRACUNIT);          // 16 §16.5.13 (1.9)
            S(fl, FL_DEST, d);
            break; }
        case FLOOR_RAISE_CRUSH:
        case FLOOR_RAISE: {
            if (floortype == FLOOR_RAISE_CRUSH) S(fl, FL_CRUSH, 1);
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED);
            fixed_t d = P_FindLowestCeilingSurrounding(sec);
            if (d > G(sec, SEC_CEILH)) d = G(sec, SEC_CEILH);
            if (floortype == FLOOR_RAISE_CRUSH) d = subw(d, 8 * FRACUNIT);
            S(fl, FL_DEST, d);
            break; }
        case FLOOR_RAISE_TURBO:
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED * 4);
            S(fl, FL_DEST, P_FindNextHighestFloor(sec, own));
            break;
        case FLOOR_RAISE_TO_NEAREST:
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, P_FindNextHighestFloor(sec, own));
            break;
        case FLOOR_RAISE_24:
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, addw(own, 24 * FRACUNIT));
            break;
        case FLOOR_RAISE_512:
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, addw(own, 512 * FRACUNIT));
            break;
        case FLOOR_RAISE_24_CHANGE: {
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, addw(own, 24 * FRACUNIT));
            if (!line) I_Error("EV_DoFloor: type 8 needs a line");
            int32_t front = G(line, LN_FRONTSEC);       // §6.2: flat and special of the front sector, not stored
            S(sec, SEC_FLOORPIC, G(front, SEC_FLOORPIC));
            S(sec, SEC_SPECIAL, G(front, SEC_SPECIAL));
            break; }
        case FLOOR_RAISE_TO_TEXTURE:
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED);
            S(fl, FL_DEST, addw(own, shortest_lower_texture(sec)));   // wraps (§6.2)
            break;
        case FLOOR_LOWER_AND_CHANGE: {
            S(fl, MV_DIR, -1); S(fl, MV_SPEED, FLOORSPEED);
            fixed_t d = P_FindLowestFloorSurrounding(sec);
            S(fl, FL_DEST, d);
            S(fl, FL_TEXTURE, G(sec, SEC_FLOORPIC));        // new flat = own, new special = 0
            S(fl, FL_NEWSPECIAL, 0);
            lower_and_change_search(fl, sec, d);
            break; }
        default:
            break;
        }
    }
    return rtn;
}

int EV_DoFloor(int32_t line, int floortype) { return do_floor(G(line, LN_TAG), line, floortype); }
int EV_DoFloorTag(int tag, int floortype) { return do_floor(tag, 0, floortype); }

// ======================= §6.3 stairs =======================
int EV_BuildStairs(int32_t line, int type) {
    int rtn = 0;
    int secnum = -1;
    int tag = G(line, LN_TAG);
    fixed_t speed = (type == TURBO16) ? FLOORSPEED * 4 : FLOORSPEED / 4;
    fixed_t stairsize = (type == TURBO16) ? 16 * FRACUNIT : 8 * FRACUNIT;
    while ((secnum = P_FindSectorFromTag(tag, secnum)) >= 0) {   // continues from the LAST step (§6.3)
        int32_t sec = SECP(secnum);
        if (G(sec, SEC_SPECDATA)) continue;
        rtn = 1;
        // step 1: the first step
        int32_t fl = P_NewMover(TK_FLOOR, sec);
        S(sec, SEC_SPECDATA, fl);
        S(fl, MV_TYPE, FLOOR_LOWER); S(fl, FL_CRUSH, 10);       // #26: type 0, crushing 10
        S(fl, MV_DIR, 1); S(fl, MV_SPEED, speed);
        fixed_t height = addw(G(sec, SEC_FLOORH), stairsize);
        S(fl, FL_DEST, height);
        int texture = G(sec, SEC_FLOORPIC);                      // the stair flat
        int ok;
        do {                                                     // steps 2..4
            ok = 0;
            int n = G(sec, SEC_LINECOUNT);
            for (int i = 0; i < n; i++) {
                int32_t ln = P_SectorLine(sec, i);
                if (!(G(ln, LN_FLAGS) & ML_TWOSIDED)) continue;
                if (G(ln, LN_FRONTSEC) != sec) continue;         // newest step in front of it
                int32_t tsec = G(ln, LN_BACKSEC);
                if (!tsec) continue;                             // NOTES: flagged two-sided without back
                if (G(tsec, SEC_FLOORPIC) != texture) continue;
                height = addw(height, stairsize);                // grows even if busy (kept mistake)
                if (G(tsec, SEC_SPECDATA)) continue;
                sec = tsec;
                secnum = G(tsec, SEC_INDEX);
                fl = P_NewMover(TK_FLOOR, sec);
                S(sec, SEC_SPECDATA, fl);
                S(fl, MV_TYPE, FLOOR_LOWER); S(fl, FL_CRUSH, 10);
                S(fl, MV_DIR, 1); S(fl, MV_SPEED, speed);
                S(fl, FL_DEST, height);
                ok = 1;
                break;
            }
        } while (ok);
    }
    return rtn;
}

// ======================= §6.4 donut =======================
int EV_DoDonut(int32_t line) {
    int rtn = 0;
    int secnum = -1;
    int tag = G(line, LN_TAG);
    while ((secnum = P_FindSectorFromTag(tag, secnum)) >= 0) {
        int32_t s1 = SECP(secnum);                       // the hole
        if (G(s1, SEC_SPECDATA)) continue;
        rtn = 1;
        int32_t s2 = getNextSector(P_SectorLine(s1, 0), s1);   // step 1: the ring
        if (!s2) break;                                  // #23: the whole rule ends
        int n = G(s2, SEC_LINECOUNT);
        for (int i = 0; i < n; i++) {                    // step 2: the two-sided flag doesn't matter
            int32_t ln = P_SectorLine(s2, i);
            int32_t s3 = G(ln, LN_BACKSEC);
            if (s3 == s1) continue;
            fixed_t dest = s3 ? G(s3, SEC_FLOORH) : 0;  // #23: no back side: height 0, flat 22
            int pic = s3 ? G(s3, SEC_FLOORPIC) : 22;
            // step 3: the ring rises (even if it has an attached mover)
            int32_t fl = P_NewMover(TK_FLOOR, s2);
            S(s2, SEC_SPECDATA, fl);
            S(fl, MV_TYPE, FLOOR_DONUT_RAISE); S(fl, FL_CRUSH, 0);
            S(fl, MV_DIR, 1); S(fl, MV_SPEED, FLOORSPEED / 2);
            S(fl, FL_TEXTURE, pic); S(fl, FL_NEWSPECIAL, 0);
            S(fl, FL_DEST, dest);
            // step 4: the hole sinks
            fl = P_NewMover(TK_FLOOR, s1);
            S(s1, SEC_SPECDATA, fl);
            S(fl, MV_TYPE, FLOOR_LOWER); S(fl, FL_CRUSH, 0);
            S(fl, MV_DIR, -1); S(fl, MV_SPEED, FLOORSPEED / 2);
            S(fl, FL_DEST, dest);
            break;
        }
    }
    return rtn;
}
