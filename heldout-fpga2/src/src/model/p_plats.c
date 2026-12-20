// p_plats.c -- chapter 08 §8: lifts and the list of 30 lifts (ACTPLAT_BASE).
// C reference model (testbench only).  GPLv2.
//
// REGISTERS: none (list in ACTPLAT_BASE, 30 words, ptr or 0)
#include "game.h"

#define PLATSPEED FRACUNIT
#define PLATWAIT  3
#define MAXPLATS  30

static inline fixed_t addw(fixed_t a, fixed_t b) { return (int32_t)((uint32_t)a + (uint32_t)b); }

void P_ClearActivePlats(void) {
    for (int i = 0; i < MAXPLATS; i++) WR(ACTPLAT_BASE + i, 0);
}

// §8.3: at most 30 lifts, one more is fatal.
static void P_AddActivePlat(int32_t plat) {
    for (int i = 0; i < MAXPLATS; i++)
        if (!RD(ACTPLAT_BASE + i)) { WR(ACTPLAT_BASE + i, plat); return; }
    I_Error("P_AddActivePlat: no more plats!");
}

static void P_RemoveActivePlat(int32_t plat) {
    for (int i = 0; i < MAXPLATS; i++)
        if (RD(ACTPLAT_BASE + i) == plat) {
            S(G(plat, MV_SECTOR), SEC_SPECDATA, 0);
            P_RemoveThinker(plat);
            WR(ACTPLAT_BASE + i, 0);
            return;
        }
    I_Error("P_RemoveActivePlat: can't find plat!");
}

// §8.3 resume (only 53, 87).
static void P_ActivateInStasis(int tag) {
    for (int i = 0; i < MAXPLATS; i++) {
        int32_t p = RD(ACTPLAT_BASE + i);
        if (p && G(p, PL_TAG) == tag && G(p, PL_STATUS) == PS_IN_STASIS)
            S(p, PL_STATUS, G(p, PL_OLDSTATUS));
    }
}

// §8.3 pause (54, 89).
void EV_StopPlat(int32_t line) {
    for (int j = 0; j < MAXPLATS; j++) {
        int32_t p = RD(ACTPLAT_BASE + j);
        if (p && G(p, PL_STATUS) != PS_IN_STASIS && G(p, PL_TAG) == G(line, LN_TAG)) {
            S(p, PL_OLDSTATUS, G(p, PL_STATUS));
            S(p, PL_STATUS, PS_IN_STASIS);
        }
    }
}

// ======================= §8.2 a lift's turn =======================
void T_PlatRaise(int32_t plat) {
    int32_t sec = G(plat, MV_SECTOR);
    int type = G(plat, MV_TYPE);
    int res;
    switch (G(plat, PL_STATUS)) {
    case PS_UP:
        res = T_MovePlane(sec, G(plat, MV_SPEED), G(plat, PL_HIGH), G(plat, PL_CRUSH), 0, 1);
        if (type == PLAT_RAISE_AND_CHANGE || type == PLAT_RAISE_NEAREST_CHANGE) {
            if (!(leveltime & 7)) S_StartSound(sec, SFX_STNMOV);
        }
        if (res == MP_CRUSHED && !G(plat, PL_CRUSH)) {
            S(plat, PL_COUNT, G(plat, PL_WAIT));
            S(plat, PL_STATUS, PS_DOWN);
            S_StartSound(sec, SFX_PSTART);
        } else if (res == MP_PASTDEST) {
            S(plat, PL_COUNT, G(plat, PL_WAIT));
            S(plat, PL_STATUS, PS_WAITING);
            S_StartSound(sec, SFX_PSTOP);
            switch (type) {
            case PLAT_BLAZE_DWU: case PLAT_DOWN_WAIT_UP:
            case PLAT_RAISE_AND_CHANGE: case PLAT_RAISE_NEAREST_CHANGE:
                P_RemoveActivePlat(plat); break;
            default: break;
            }
        }
        break;
    case PS_DOWN:
        res = T_MovePlane(sec, G(plat, MV_SPEED), G(plat, PL_LOW), 0, 0, -1);
        if (res == MP_PASTDEST) {
            S(plat, PL_COUNT, G(plat, PL_WAIT));
            S(plat, PL_STATUS, PS_WAITING);
            S_StartSound(sec, SFX_PSTOP);
        }
        break;
    case PS_WAITING:
        S(plat, PL_COUNT, G(plat, PL_COUNT) - 1);
        if (!G(plat, PL_COUNT)) {
            if (G(sec, SEC_FLOORH) == G(plat, PL_LOW)) S(plat, PL_STATUS, PS_UP);
            else S(plat, PL_STATUS, PS_DOWN);
            S_StartSound(sec, SFX_PSTART);
        }
        break;
    case PS_IN_STASIS:
        break;
    }
}

// ======================= §8.1 lift types =======================
// amount: 24 or 32 for PLAT_RAISE_AND_CHANGE (whole units)
int EV_DoPlat(int32_t line, int type, int amount) {
    int rtn = 0;
    int secnum = -1;
    int tag = G(line, LN_TAG);
    if (type == PLAT_PERPETUAL) P_ActivateInStasis(tag);      // §8.3 resume first
    while ((secnum = P_FindSectorFromTag(tag, secnum)) >= 0) {
        int32_t sec = SECP(secnum);
        if (G(sec, SEC_SPECDATA)) continue;
        rtn = 1;
        int32_t plat = P_NewMover(TK_PLAT, sec);
        S(plat, MV_TYPE, type);
        S(sec, SEC_SPECDATA, plat);
        S(plat, PL_CRUSH, 0);
        S(plat, PL_TAG, tag);                                  // §8.1: tag of the line
        fixed_t own = G(sec, SEC_FLOORH);
        switch (type) {
        case PLAT_RAISE_NEAREST_CHANGE:
            S(plat, MV_SPEED, PLATSPEED / 2);
            S(sec, SEC_FLOORPIC, G(G(line, LN_FRONTSEC), SEC_FLOORPIC));
            S(plat, PL_HIGH, P_FindNextHighestFloor(sec, own));
            S(plat, PL_WAIT, 0);
            S(plat, PL_STATUS, PS_UP);
            S(sec, SEC_SPECIAL, 0);                            // type 3 clears the special
            S_StartSound(sec, SFX_STNMOV);
            break;
        case PLAT_RAISE_AND_CHANGE:
            S(plat, MV_SPEED, PLATSPEED / 2);
            S(sec, SEC_FLOORPIC, G(G(line, LN_FRONTSEC), SEC_FLOORPIC));
            S(plat, PL_HIGH, addw(own, amount * FRACUNIT));
            S(plat, PL_WAIT, 0);
            S(plat, PL_STATUS, PS_UP);
            S_StartSound(sec, SFX_STNMOV);
            break;
        case PLAT_DOWN_WAIT_UP:
        case PLAT_BLAZE_DWU: {
            S(plat, MV_SPEED, type == PLAT_BLAZE_DWU ? PLATSPEED * 8 : PLATSPEED * 4);
            fixed_t low = P_FindLowestFloorSurrounding(sec);
            if (low > own) low = own;
            S(plat, PL_LOW, low);
            S(plat, PL_HIGH, own);
            S(plat, PL_WAIT, 35 * PLATWAIT);
            S(plat, PL_STATUS, PS_DOWN);
            S_StartSound(sec, SFX_PSTART);
            break; }
        case PLAT_PERPETUAL: {
            S(plat, MV_SPEED, PLATSPEED);
            fixed_t low = P_FindLowestFloorSurrounding(sec);
            if (low > own) low = own;
            S(plat, PL_LOW, low);
            fixed_t high = P_FindHighestFloorSurrounding(sec);
            if (high < own) high = own;
            S(plat, PL_HIGH, high);
            S(plat, PL_WAIT, 35 * PLATWAIT);
            S(plat, PL_STATUS, P_Random() & 1);                // one draw: even up, odd down
            S_StartSound(sec, SFX_PSTART);
            break; }
        }
        P_AddActivePlat(plat);
    }
    return rtn;
}
