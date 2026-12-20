// p_ceilng.c -- chapter 08 §7: ceilings and the list of 30 active ceilings (ACTCEIL_BASE).
// C reference model (testbench only).  GPLv2.
//
// REGISTERS: none (list in ACTCEIL_BASE, 30 words, ptr or 0)
#include "game.h"

#define CEILSPEED FRACUNIT
#define MAXCEILINGS 30

static inline fixed_t addw(fixed_t a, fixed_t b) { return (int32_t)((uint32_t)a + (uint32_t)b); }

void P_ClearActiveCeilings(void) {
    for (int i = 0; i < MAXCEILINGS; i++) WR(ACTCEIL_BASE + i, 0);
}

// §7.3: first free place; if the list is full the ceiling isn't listed.
static void P_AddActiveCeiling(int32_t c) {
    for (int i = 0; i < MAXCEILINGS; i++)
        if (!RD(ACTCEIL_BASE + i)) { WR(ACTCEIL_BASE + i, c); return; }
}

// §7.3: an unlisted ceiling can't end: it stays and arrives again every tic.
static void P_RemoveActiveCeiling(int32_t c) {
    for (int i = 0; i < MAXCEILINGS; i++)
        if (RD(ACTCEIL_BASE + i) == c) {
            S(G(c, MV_SECTOR), SEC_SPECDATA, 0);
            P_RemoveThinker(c);
            WR(ACTCEIL_BASE + i, 0);
            break;
        }
}

// §7.3 resume: paused listed ceilings with the tag get their remembered direction back.
static void P_ActivateInStasisCeiling(int32_t line) {
    for (int i = 0; i < MAXCEILINGS; i++) {
        int32_t c = RD(ACTCEIL_BASE + i);
        if (c && G(c, CE_TAG) == G(line, LN_TAG) && G(c, MV_DIR) == 0)
            S(c, MV_DIR, G(c, CE_OLDDIR));
    }
}

// §7.3 pause (57, 74).
int EV_CeilingCrushStop(int32_t line) {
    int rtn = 0;
    for (int i = 0; i < MAXCEILINGS; i++) {
        int32_t c = RD(ACTCEIL_BASE + i);
        if (c && G(c, CE_TAG) == G(line, LN_TAG) && G(c, MV_DIR) != 0) {
            S(c, CE_OLDDIR, G(c, MV_DIR));
            S(c, MV_DIR, 0);
            rtn = 1;
        }
    }
    return rtn;
}

// ======================= §7.2 a ceiling's turn =======================
void T_MoveCeiling(int32_t c) {
    int32_t sec = G(c, MV_SECTOR);
    int type = G(c, MV_TYPE);
    int res;
    switch (G(c, MV_DIR)) {
    case 0: break;      // paused
    case 1:             // up, crushing 0
        res = T_MovePlane(sec, G(c, MV_SPEED), G(c, CE_TOP), 0, 1, 1);
        if (!(leveltime & 7) && type != CEIL_SILENT_CRUSH_AND_RAISE) S_StartSound(sec, SFX_STNMOV);
        if (res == MP_PASTDEST) {
            switch (type) {
            case CEIL_RAISE_TO_HIGHEST: P_RemoveActiveCeiling(c); break;
            case CEIL_SILENT_CRUSH_AND_RAISE: S_StartSound(sec, SFX_PSTOP); /* fall through */
            case CEIL_FAST_CRUSH_AND_RAISE:
            case CEIL_CRUSH_AND_RAISE: S(c, MV_DIR, -1); break;
            default: break;
            }
        }
        break;
    case -1:            // down, own crushing value
        res = T_MovePlane(sec, G(c, MV_SPEED), G(c, CE_BOTTOM), G(c, CE_CRUSH), 1, -1);
        if (!(leveltime & 7) && type != CEIL_SILENT_CRUSH_AND_RAISE) S_StartSound(sec, SFX_STNMOV);
        if (res == MP_PASTDEST) {
            switch (type) {
            case CEIL_SILENT_CRUSH_AND_RAISE: S_StartSound(sec, SFX_PSTOP); /* fall through */
            case CEIL_CRUSH_AND_RAISE: S(c, MV_SPEED, CEILSPEED); /* fall through */
            case CEIL_FAST_CRUSH_AND_RAISE: S(c, MV_DIR, 1); break;
            case CEIL_LOWER_AND_CRUSH:
            case CEIL_LOWER_TO_FLOOR: P_RemoveActiveCeiling(c); break;
            default: break;
            }
        } else if (res == MP_CRUSHED) {
            switch (type) {
            case CEIL_SILENT_CRUSH_AND_RAISE:
            case CEIL_CRUSH_AND_RAISE:
            case CEIL_LOWER_AND_CRUSH: S(c, MV_SPEED, CEILSPEED / 8); break;
            default: break;
            }
        }
        break;
    default: break;
    }
}

// ======================= §7.1 ceiling types =======================
int EV_DoCeiling(int32_t line, int type) {
    int rtn = 0;
    int secnum = -1;
    // §7.3 resume first for 3, 4, 5 (doesn't count as started)
    if (type == CEIL_FAST_CRUSH_AND_RAISE || type == CEIL_SILENT_CRUSH_AND_RAISE || type == CEIL_CRUSH_AND_RAISE)
        P_ActivateInStasisCeiling(line);
    while ((secnum = P_FindSectorFromTag(G(line, LN_TAG), secnum)) >= 0) {
        int32_t sec = SECP(secnum);
        if (G(sec, SEC_SPECDATA)) continue;
        rtn = 1;
        int32_t c = P_NewMover(TK_CEILING, sec);
        S(sec, SEC_SPECDATA, c);
        S(c, CE_CRUSH, 0);
        switch (type) {
        case CEIL_FAST_CRUSH_AND_RAISE:
            S(c, CE_CRUSH, 1);
            S(c, CE_TOP, G(sec, SEC_CEILH));
            S(c, CE_BOTTOM, addw(G(sec, SEC_FLOORH), 8 * FRACUNIT));
            S(c, MV_DIR, -1);
            S(c, MV_SPEED, CEILSPEED * 2);
            break;
        case CEIL_SILENT_CRUSH_AND_RAISE:
        case CEIL_CRUSH_AND_RAISE:
            S(c, CE_CRUSH, 1);
            S(c, CE_TOP, G(sec, SEC_CEILH));
            /* fall through */
        case CEIL_LOWER_AND_CRUSH:
        case CEIL_LOWER_TO_FLOOR:
            S(c, CE_BOTTOM, G(sec, SEC_FLOORH));
            if (type != CEIL_LOWER_TO_FLOOR) S(c, CE_BOTTOM, addw(G(c, CE_BOTTOM), 8 * FRACUNIT));
            S(c, MV_DIR, -1);
            S(c, MV_SPEED, CEILSPEED);
            break;
        case CEIL_RAISE_TO_HIGHEST:
            S(c, CE_TOP, P_FindHighestCeilingSurrounding(sec));
            S(c, MV_DIR, 1);
            S(c, MV_SPEED, CEILSPEED);
            break;
        }
        S(c, CE_TAG, G(sec, SEC_TAG));     // §7.1: stores the tag of its sector
        S(c, MV_TYPE, type);
        P_AddActiveCeiling(c);
    }
    return rtn;
}
