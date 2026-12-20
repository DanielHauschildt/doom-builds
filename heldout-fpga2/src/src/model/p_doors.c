#include <stdio.h>
#include <stdlib.h>
// p_doors.c -- chapter 08 §5.2 .. §5.5: doors.  C reference model (testbench only).  GPLv2.
//
// REGISTERS: none
#include "game.h"

#define VDOORSPEED (FRACUNIT * 2)
#define VDOORWAIT  150

static inline fixed_t subw(fixed_t a, fixed_t b) { return (int32_t)((uint32_t)a - (uint32_t)b); }

static void door_end(int32_t door) {
    S(G(door, MV_SECTOR), SEC_SPECDATA, 0);
    P_RemoveThinker(door);
}

// ======================= §5.3 a door's turn =======================
void T_VerticalDoor(int32_t door) {
    int32_t sec = G(door, MV_SECTOR);
    int type = G(door, MV_TYPE);
    int res;
    switch (G(door, MV_DIR)) {
    case 0:   // waiting
        S(door, DR_TOPCOUNT, G(door, DR_TOPCOUNT) - 1);
        if (!G(door, DR_TOPCOUNT)) {
            switch (type) {
            case DOOR_BLAZE_RAISE: S(door, MV_DIR, -1); S_StartSound(sec, SFX_BDCLS); break;
            case DOOR_NORMAL:      S(door, MV_DIR, -1); S_StartSound(sec, SFX_DORCLS); break;
            case DOOR_CLOSE30_OPEN: S(door, MV_DIR, 1); S_StartSound(sec, SFX_DOROPN); break;
            default: break;    // remaining wait goes on falling below 0
            }
        }
        break;
    case 2:   // first wait (5 minutes)
        S(door, DR_TOPCOUNT, G(door, DR_TOPCOUNT) - 1);
        if (!G(door, DR_TOPCOUNT)) {
            if (type == DOOR_RAISE_IN_5MIN) {
                S(door, MV_DIR, 1);
                S(door, MV_TYPE, DOOR_NORMAL);
                S_StartSound(sec, SFX_DOROPN);
            }
        }
        break;
    case -1:  // closing: toward the floor at its height in this tic; doors never crush
        res = T_MovePlane(sec, G(door, MV_SPEED), G(sec, SEC_FLOORH), 0, 1, -1);
        if (res == MP_PASTDEST) {
            switch (type) {
            case DOOR_BLAZE_RAISE: case DOOR_BLAZE_CLOSE:
                door_end(door); S_StartSound(sec, SFX_BDCLS); break;
            case DOOR_NORMAL: case DOOR_CLOSE:
                door_end(door); break;
            case DOOR_CLOSE30_OPEN:
                S(door, MV_DIR, 0); S(door, DR_TOPCOUNT, 35 * 30); break;
            default: break;    // 3, 4, 6: stays closing, arrives again every tic
            }
        } else if (res == MP_CRUSHED) {
            switch (type) {
            case DOOR_BLAZE_CLOSE: case DOOR_CLOSE: break;   // tries again next tic
            default:
                S(door, MV_DIR, 1); S_StartSound(sec, SFX_DOROPN); break;   // even fast doors: doropn
            }
        }
        break;
    case 1:   // opening
        res = T_MovePlane(sec, G(door, MV_SPEED), G(door, DR_TOPHEIGHT), 0, 1, 1);
        if (res == MP_PASTDEST) {
            switch (type) {
            case DOOR_BLAZE_RAISE: case DOOR_NORMAL:
                S(door, MV_DIR, 0); S(door, DR_TOPCOUNT, G(door, DR_TOPWAIT)); break;
            case DOOR_CLOSE30_OPEN: case DOOR_BLAZE_OPEN: case DOOR_OPEN:
                door_end(door); break;
            default: break;    // 2, 4, 7: stays opening
            }
        }
        break;
    default: break;
    }
}

// ======================= §5.2 tagged doors =======================
static int do_door(int tag, int type) {
    int rtn = 0;
    int secnum = -1;
    while ((secnum = P_FindSectorFromTag(tag, secnum)) >= 0) {
        int32_t sec = SECP(secnum);
        if (G(sec, SEC_SPECDATA)) continue;
        rtn = 1;
        int32_t door = P_NewMover(TK_DOOR, sec);
        S(sec, SEC_SPECDATA, door);
        S(door, MV_TYPE, type);
        S(door, DR_TOPWAIT, VDOORWAIT);
        S(door, MV_SPEED, VDOORSPEED);
        switch (type) {
        case DOOR_BLAZE_CLOSE:
            S(door, DR_TOPHEIGHT, subw(P_FindLowestCeilingSurrounding(sec), 4 * FRACUNIT));
            S(door, MV_DIR, -1);
            S(door, MV_SPEED, VDOORSPEED * 4);
            S_StartSound(sec, SFX_BDCLS);
            break;
        case DOOR_CLOSE:
            S(door, DR_TOPHEIGHT, subw(P_FindLowestCeilingSurrounding(sec), 4 * FRACUNIT));
            S(door, MV_DIR, -1);
            S_StartSound(sec, SFX_DORCLS);
            break;
        case DOOR_CLOSE30_OPEN:
            S(door, DR_TOPHEIGHT, G(sec, SEC_CEILH));
            S(door, MV_DIR, -1);
            S_StartSound(sec, SFX_DORCLS);
            break;
        case DOOR_BLAZE_RAISE: case DOOR_BLAZE_OPEN:
            S(door, MV_DIR, 1);
            S(door, DR_TOPHEIGHT, subw(P_FindLowestCeilingSurrounding(sec), 4 * FRACUNIT));
            S(door, MV_SPEED, VDOORSPEED * 4);
            if (G(door, DR_TOPHEIGHT) != G(sec, SEC_CEILH)) S_StartSound(sec, SFX_BDOPN);
            break;
        case DOOR_NORMAL: case DOOR_OPEN:
            S(door, MV_DIR, 1);
            S(door, DR_TOPHEIGHT, subw(P_FindLowestCeilingSurrounding(sec), 4 * FRACUNIT));
            if (G(door, DR_TOPHEIGHT) != G(sec, SEC_CEILH)) S_StartSound(sec, SFX_DOROPN);
            break;
        default: break;
        }
    }
    return rtn;
}

int EV_DoDoor(int32_t line, int type) { return do_door(G(line, LN_TAG), type); }
int EV_DoDoorTag(int tag, int type) { return do_door(tag, type); }

// §5.2 key check for 99, 133..137 (switch message).  Returns 1 if the player may go on.
int EV_DoLockedDoor(int32_t line, int type, int32_t thing) {
    int32_t p = G(thing, MO_PLAYER);
    if (!p) return 0;
    switch (G(line, LN_SPECIAL)) {
    case 99: case 133:    // blue
        if (!G(p, P_CARDS + 0) && !G(p, P_CARDS + 3)) {
            P_SetMessage(p, TXT_NEED_BLUE_KEY_FOR_SWITCH); S_StartSound(0, SFX_OOF); return 0; }
        break;
    case 134: case 135:   // red
        if (!G(p, P_CARDS + 2) && !G(p, P_CARDS + 5)) {
            P_SetMessage(p, TXT_NEED_RED_KEY_FOR_SWITCH); S_StartSound(0, SFX_OOF); return 0; }
        break;
    case 136: case 137:   // yellow
        if (!G(p, P_CARDS + 1) && !G(p, P_CARDS + 4)) {
            P_SetMessage(p, TXT_NEED_YELLOW_KEY_FOR_SWITCH); S_StartSound(0, SFX_OOF); return 0; }
        break;
    }
    return EV_DoDoor(line, type);
}

// ======================= §5.4 direct doors =======================
void EV_VerticalDoor(int32_t line, int32_t thing) {
    int32_t p = G(thing, MO_PLAYER);
    int sp = G(line, LN_SPECIAL);
    // step 1: keys
    switch (sp) {
    case 26: case 32:     // blue
        if (!p) return;
        if (!G(p, P_CARDS + 0) && !G(p, P_CARDS + 3)) {
            P_SetMessage(p, TXT_NEED_BLUE_KEY_FOR_DOOR); S_StartSound(0, SFX_OOF); return; }
        break;
    case 27: case 34:     // yellow
        if (!p) return;
        if (!G(p, P_CARDS + 1) && !G(p, P_CARDS + 4)) {
            P_SetMessage(p, TXT_NEED_YELLOW_KEY_FOR_DOOR); S_StartSound(0, SFX_OOF); return; }
        break;
    case 28: case 33:     // red
        if (!p) return;
        if (!G(p, P_CARDS + 2) && !G(p, P_CARDS + 5)) {
            P_SetMessage(p, TXT_NEED_RED_KEY_FOR_DOOR); S_StartSound(0, SFX_OOF); return; }
        break;
    }
    // step 2: a line without a back side is fatal
    if (!G(line, LN_SIDE1)) I_Error("EV_VerticalDoor: DR special type on 1-sided linedef");
    int32_t sec = G(G(line, LN_SIDE1), SD_SECTOR);

    // step 3: attached mover, specials 1, 26, 27, 28, 117.  The "direction" word is the field at the
    // door's direction position of whatever mover is attached (§5.4 table, original mistake).
    int32_t mv = G(sec, SEC_SPECDATA);
    if (mv) {
        switch (sp) {
        case 1: case 26: case 27: case 28: case 117: {
            int fld;
            switch (G(mv, TH_KIND)) {
            case TK_PLAT:    fld = PL_WAIT; break;        // lift: wait
            case TK_CEILING: fld = MV_SPEED; break;       // ceiling: speed
            case TK_FLOOR:   fld = FL_NEWSPECIAL; break;  // floor: new special
            default:         fld = MV_DIR; break;         // door: direction
            }
            if (G(mv, fld) == -1) S(mv, fld, 1);          // closing: opens again
            else {
                if (!p) return;                           // a monster does nothing
                S(mv, fld, -1);                           // a player makes it close
            }
            return; }
        default: break;
        }
    }

    // step 4: new door; sound first, always
    if (sp == 117 || sp == 118) S_StartSound(sec, SFX_BDOPN);
    else S_StartSound(sec, SFX_DOROPN);
    int32_t door = P_NewMover(TK_DOOR, sec);
    S(sec, SEC_SPECDATA, door);
    S(door, MV_DIR, 1);
    S(door, MV_SPEED, VDOORSPEED);
    S(door, DR_TOPWAIT, VDOORWAIT);
    switch (sp) {
    case 1: case 26: case 27: case 28:
        S(door, MV_TYPE, DOOR_NORMAL); break;
    case 31: case 32: case 33: case 34:
        S(door, MV_TYPE, DOOR_OPEN); S(line, LN_SPECIAL, 0); break;
    case 117:
        S(door, MV_TYPE, DOOR_BLAZE_RAISE); S(door, MV_SPEED, VDOORSPEED * 4); break;
    case 118:
        S(door, MV_TYPE, DOOR_BLAZE_OPEN); S(line, LN_SPECIAL, 0); S(door, MV_SPEED, VDOORSPEED * 4); break;
    }
    S(door, DR_TOPHEIGHT, subw(P_FindLowestCeilingSurrounding(sec), 4 * FRACUNIT));
}

// ======================= §5.5 doors that start with the level =======================
void P_SpawnDoorCloseIn30(int32_t sec) {
    int32_t door = P_NewMover(TK_DOOR, sec);
    S(sec, SEC_SPECDATA, door);
    S(sec, SEC_SPECIAL, 0);
    S(door, MV_DIR, 0);
    S(door, MV_TYPE, DOOR_NORMAL);
    S(door, MV_SPEED, VDOORSPEED);
    S(door, DR_TOPCOUNT, 30 * 35);          // top height and wait stay 0
}

void P_SpawnDoorRaiseIn5Mins(int32_t sec) {
    int32_t door = P_NewMover(TK_DOOR, sec);
    S(sec, SEC_SPECDATA, door);
    S(sec, SEC_SPECIAL, 0);
    S(door, MV_DIR, 2);
    S(door, MV_TYPE, DOOR_RAISE_IN_5MIN);
    S(door, MV_SPEED, VDOORSPEED);
    S(door, DR_TOPHEIGHT, subw(P_FindLowestCeilingSurrounding(sec), 4 * FRACUNIT));
    S(door, DR_TOPWAIT, VDOORWAIT);
    S(door, DR_TOPCOUNT, 5 * 60 * 35);
}
