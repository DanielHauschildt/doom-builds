#include <stdio.h>
#include <stdlib.h>
// p_spec.c -- chapter 08: neighbor heights (§0.2), line specials (§1, §2), sector specials (§3),
// start of a level (§12), end of tic work (§1 step 3, §11), animation tables at boot (§11.1),
// mover dispatch.  C reference model (testbench only).  GPLv2.
//
// REGISTERS:
//   timelimit       deathmatch time limit in minutes (set by the flow from -timer/-avg)
//   levelTimer      1 if the level timer runs (§12 step 1)
//   levelTimeCount  remaining tics of the level timer
//   numanims        number of cycles stored at ANIMDEF_BASE (boot)
//   numscrolls      number of scrolling lines stored at SCROLL_BASE (declared in game.h)
#include "game.h"

int timelimit;
int levelTimer;
int levelTimeCount;
int numanims;
int numscrolls;

#define ANIM_SIZE   4      // ANIMDEF_BASE record: istexture, picnum (last), basepic (first), numpics
#define AN_ISTEX    0
#define AN_PICNUM   1
#define AN_BASEPIC  2
#define AN_NUMPICS  3
#define MAXANIMS    32
#define MAXLINEANIMS 64

// ======================= neighbors (§0.1, §0.2) =======================

int32_t P_SectorLine(int32_t sec, int i) { return RD(G(sec, SEC_LINES) + i); }

// §0.1 neighbor: the flag two-sided alone decides; a flagged line without a back side gives none.
int32_t getNextSector(int32_t line, int32_t sec) {
    if (!(G(line, LN_FLAGS) & ML_TWOSIDED)) return 0;
    if (G(line, LN_FRONTSEC) == sec) return G(line, LN_BACKSEC);
    return G(line, LN_FRONTSEC);
}

// §0.1 tagged sectors, in map order (tag 0 included).
int P_FindSectorFromTag(int tag, int start) {
    for (int i = start + 1; i < numsectors; i++)
        if (G(SECP(i), SEC_TAG) == tag) return i;
    return -1;
}

// §0.2 lowest floor: own floor and neighbors.
fixed_t P_FindLowestFloorSurrounding(int32_t sec) {
    fixed_t floor = G(sec, SEC_FLOORH);
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t other = getNextSector(P_SectorLine(sec, i), sec);
        if (!other) continue;
        if (G(other, SEC_FLOORH) < floor) floor = G(other, SEC_FLOORH);
    }
    return floor;
}

// §0.2 highest floor: neighbors only, at least -500 units.
fixed_t P_FindHighestFloorSurrounding(int32_t sec) {
    fixed_t floor = -500 * FRACUNIT;
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t other = getNextSector(P_SectorLine(sec, i), sec);
        if (!other) continue;
        if (G(other, SEC_FLOORH) > floor) floor = G(other, SEC_FLOORH);
    }
    return floor;
}

// §0.2 next floor, with the overflow rule (decision #9): every neighbor floor above the limit is
// collected (once per line); the 22nd collected also becomes the new limit; a 23rd is fatal.
// Result = lowest collected, or currentheight if none.  (Running minimum = same result as a list.)
fixed_t P_FindNextHighestFloor(int32_t sec, fixed_t currentheight) {
    fixed_t limit = currentheight, min = 0;
    int h = 0;
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t other = getNextSector(P_SectorLine(sec, i), sec);
        if (!other) continue;
        fixed_t f = G(other, SEC_FLOORH);
        if (f > limit) {
            if (h == 22) I_Error("P_FindNextHighestFloor: more than 22 higher neighbor floors");  // 23rd
            if (h == 0 || f < min) min = f;
            h++;
            if (h == 22) limit = f;            // 22nd overwrites the comparison height
        }
    }
    return h ? min : currentheight;
}

// §0.2 lowest ceiling: neighbors only, MAXINT without.
fixed_t P_FindLowestCeilingSurrounding(int32_t sec) {
    fixed_t height = MAXINT;
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t other = getNextSector(P_SectorLine(sec, i), sec);
        if (!other) continue;
        if (G(other, SEC_CEILH) < height) height = G(other, SEC_CEILH);
    }
    return height;
}

// §0.2 highest ceiling: neighbors only, at least 0.
fixed_t P_FindHighestCeilingSurrounding(int32_t sec) {
    fixed_t height = 0;
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t other = getNextSector(P_SectorLine(sec, i), sec);
        if (!other) continue;
        if (G(other, SEC_CEILH) > height) height = G(other, SEC_CEILH);
    }
    return height;
}

// §0.2 darkest light: min of max (the caller passes the own light) and the neighbors' lights.
int P_FindMinSurroundingLight(int32_t sec, int max) {
    int min = max;
    int n = G(sec, SEC_LINECOUNT);
    for (int i = 0; i < n; i++) {
        int32_t check = getNextSector(P_SectorLine(sec, i), sec);
        if (!check) continue;
        if (G(check, SEC_LIGHT) < min) min = G(check, SEC_LIGHT);
    }
    return min;
}

// ======================= §1.1 crossing a line =======================
// side = the side the object came FROM (0 front, 1 back).  Called by P_TryMove (05 §4.3).
void P_CrossSpecialLine(int32_t line, int side, int32_t thing) {
    if (!G(thing, MO_PLAYER)) {
        // §1.1 rule 1: these missiles trigger nothing (16 §16.5.11, version 1.9)
        switch (G(thing, MO_TYPE)) {
        case MT_ROCKET: case MT_PLASMA_SHOT: case MT_BFG_SHOT:
        case MT_IMP_SHOT: case MT_CACODEMON_SHOT: case MT_BARON_SHOT:
            return;
        default: break;
        }
        // §1.1 rule 2: others trigger only 4, 10, 88, 39, 97, 125, 126
        int sp = G(line, LN_SPECIAL);
        if (!(sp == 39 || sp == 97 || sp == 125 || sp == 126 || sp == 4 || sp == 10 || sp == 88)) return;
    }

    // §2: crossing specials.  "Once" specials are set to 0 after the effect, whatever it did (§1.1).
    switch (G(line, LN_SPECIAL)) {
    // ---- once ----
    case 2:   EV_DoDoor(line, DOOR_OPEN);             S(line, LN_SPECIAL, 0); break;
    case 3:   EV_DoDoor(line, DOOR_CLOSE);            S(line, LN_SPECIAL, 0); break;
    case 4:   EV_DoDoor(line, DOOR_NORMAL);           S(line, LN_SPECIAL, 0); break;
    case 5:   EV_DoFloor(line, FLOOR_RAISE);          S(line, LN_SPECIAL, 0); break;
    case 6:   EV_DoCeiling(line, CEIL_FAST_CRUSH_AND_RAISE); S(line, LN_SPECIAL, 0); break;
    case 8:   EV_BuildStairs(line, BUILD8);           S(line, LN_SPECIAL, 0); break;
    case 10:  EV_DoPlat(line, PLAT_DOWN_WAIT_UP, 0);  S(line, LN_SPECIAL, 0); break;
    case 12:  EV_LightTurnOn(line, 0);                S(line, LN_SPECIAL, 0); break;
    case 13:  EV_LightTurnOn(line, 255);              S(line, LN_SPECIAL, 0); break;
    case 16:  EV_DoDoor(line, DOOR_CLOSE30_OPEN);     S(line, LN_SPECIAL, 0); break;
    case 17:  EV_StartLightStrobing(line);            S(line, LN_SPECIAL, 0); break;
    case 19:  EV_DoFloor(line, FLOOR_LOWER);          S(line, LN_SPECIAL, 0); break;
    case 22:  EV_DoPlat(line, PLAT_RAISE_NEAREST_CHANGE, 0); S(line, LN_SPECIAL, 0); break;
    case 25:  EV_DoCeiling(line, CEIL_CRUSH_AND_RAISE); S(line, LN_SPECIAL, 0); break;
    case 30:  EV_DoFloor(line, FLOOR_RAISE_TO_TEXTURE); S(line, LN_SPECIAL, 0); break;
    case 35:  EV_LightTurnOn(line, 35);               S(line, LN_SPECIAL, 0); break;
    case 36:  EV_DoFloor(line, FLOOR_TURBO_LOWER);    S(line, LN_SPECIAL, 0); break;
    case 37:  EV_DoFloor(line, FLOOR_LOWER_AND_CHANGE); S(line, LN_SPECIAL, 0); break;
    case 38:  EV_DoFloor(line, FLOOR_LOWER_TO_LOWEST); S(line, LN_SPECIAL, 0); break;
    case 39:  EV_Teleport(line, side, thing);         S(line, LN_SPECIAL, 0); break;
    case 40:  // §2.3: the floor part never finds a free sector; kept as in the original
              EV_DoCeiling(line, CEIL_RAISE_TO_HIGHEST);
              EV_DoFloor(line, FLOOR_LOWER_TO_LOWEST); S(line, LN_SPECIAL, 0); break;
    case 44:  EV_DoCeiling(line, CEIL_LOWER_AND_CRUSH); S(line, LN_SPECIAL, 0); break;
    case 52:  G_ExitLevel(); break;                   // §2.5: "again"
    case 53:  EV_DoPlat(line, PLAT_PERPETUAL, 0);     S(line, LN_SPECIAL, 0); break;
    case 54:  EV_StopPlat(line);                      S(line, LN_SPECIAL, 0); break;
    case 56:  EV_DoFloor(line, FLOOR_RAISE_CRUSH);    S(line, LN_SPECIAL, 0); break;
    case 57:  EV_CeilingCrushStop(line);              S(line, LN_SPECIAL, 0); break;
    case 58:  EV_DoFloor(line, FLOOR_RAISE_24);       S(line, LN_SPECIAL, 0); break;
    case 59:  EV_DoFloor(line, FLOOR_RAISE_24_CHANGE); S(line, LN_SPECIAL, 0); break;
    case 100: EV_BuildStairs(line, TURBO16);          S(line, LN_SPECIAL, 0); break;
    case 104: EV_TurnTagLightsOff(line);              S(line, LN_SPECIAL, 0); break;
    case 108: EV_DoDoor(line, DOOR_BLAZE_RAISE);      S(line, LN_SPECIAL, 0); break;
    case 109: EV_DoDoor(line, DOOR_BLAZE_OPEN);       S(line, LN_SPECIAL, 0); break;
    case 110: EV_DoDoor(line, DOOR_BLAZE_CLOSE);      S(line, LN_SPECIAL, 0); break;
    case 119: EV_DoFloor(line, FLOOR_RAISE_TO_NEAREST); S(line, LN_SPECIAL, 0); break;
    case 121: EV_DoPlat(line, PLAT_BLAZE_DWU, 0);     S(line, LN_SPECIAL, 0); break;
    case 124: G_SecretExitLevel(); break;             // §2.5: "again"
    case 125: // §2.5: teleport not for players; a player's body doesn't use it up
              if (!G(thing, MO_PLAYER)) { EV_Teleport(line, side, thing); S(line, LN_SPECIAL, 0); }
              break;
    case 130: EV_DoFloor(line, FLOOR_RAISE_TURBO);    S(line, LN_SPECIAL, 0); break;
    case 141: EV_DoCeiling(line, CEIL_SILENT_CRUSH_AND_RAISE); S(line, LN_SPECIAL, 0); break;
    // ---- again ----
    case 72:  EV_DoCeiling(line, CEIL_LOWER_AND_CRUSH); break;
    case 73:  EV_DoCeiling(line, CEIL_CRUSH_AND_RAISE); break;
    case 74:  EV_CeilingCrushStop(line); break;
    case 75:  EV_DoDoor(line, DOOR_CLOSE); break;
    case 76:  EV_DoDoor(line, DOOR_CLOSE30_OPEN); break;
    case 77:  EV_DoCeiling(line, CEIL_FAST_CRUSH_AND_RAISE); break;
    case 79:  EV_LightTurnOn(line, 35); break;
    case 80:  EV_LightTurnOn(line, 0); break;
    case 81:  EV_LightTurnOn(line, 255); break;
    case 82:  EV_DoFloor(line, FLOOR_LOWER_TO_LOWEST); break;
    case 83:  EV_DoFloor(line, FLOOR_LOWER); break;
    case 84:  EV_DoFloor(line, FLOOR_LOWER_AND_CHANGE); break;
    case 86:  EV_DoDoor(line, DOOR_OPEN); break;
    case 87:  EV_DoPlat(line, PLAT_PERPETUAL, 0); break;
    case 88:  EV_DoPlat(line, PLAT_DOWN_WAIT_UP, 0); break;
    case 89:  EV_StopPlat(line); break;
    case 90:  EV_DoDoor(line, DOOR_NORMAL); break;
    case 91:  EV_DoFloor(line, FLOOR_RAISE); break;
    case 92:  EV_DoFloor(line, FLOOR_RAISE_24); break;
    case 93:  EV_DoFloor(line, FLOOR_RAISE_24_CHANGE); break;
    case 94:  EV_DoFloor(line, FLOOR_RAISE_CRUSH); break;
    case 95:  EV_DoPlat(line, PLAT_RAISE_NEAREST_CHANGE, 0); break;
    case 96:  EV_DoFloor(line, FLOOR_RAISE_TO_TEXTURE); break;
    case 97:  EV_Teleport(line, side, thing); break;
    case 98:  EV_DoFloor(line, FLOOR_TURBO_LOWER); break;
    case 105: EV_DoDoor(line, DOOR_BLAZE_RAISE); break;
    case 106: EV_DoDoor(line, DOOR_BLAZE_OPEN); break;
    case 107: EV_DoDoor(line, DOOR_BLAZE_CLOSE); break;
    case 120: EV_DoPlat(line, PLAT_BLAZE_DWU, 0); break;
    case 126: if (!G(thing, MO_PLAYER)) EV_Teleport(line, side, thing); break;
    case 128: EV_DoFloor(line, FLOOR_RAISE_TO_NEAREST); break;
    case 129: EV_DoFloor(line, FLOOR_RAISE_TURBO); break;
    default: break;
    }
}

// ======================= §1.3 shooting a line =======================
void P_ShootSpecialLine(int32_t thing, int32_t line) {
    // §1.3: another object than a player's body triggers only 46
    if (!G(thing, MO_PLAYER) && G(line, LN_SPECIAL) != 46) return;
    switch (G(line, LN_SPECIAL)) {
    case 24: EV_DoFloor(line, FLOOR_RAISE);  P_ChangeSwitchTexture(line, 0); break;   // once
    case 46: EV_DoDoor(line, DOOR_OPEN);     P_ChangeSwitchTexture(line, 1); break;   // again
    case 47: EV_DoPlat(line, PLAT_RAISE_NEAREST_CHANGE, 0); P_ChangeSwitchTexture(line, 0); break;
    default: break;
    }
}

// ======================= §1.2 using a line =======================
// Returns 1 if the use counts as a success.  A monster passes side 0 (06 §4.1).
int P_UseSpecialLine(int32_t thing, int32_t line, int side) {
    int sp = G(line, LN_SPECIAL);
    // §1.2 step 1: from the back nothing happens; 124 counts as a success
    if (side) {
        if (sp != 124) return 0;
    }
    // §1.2 step 2: other objects
    if (!G(thing, MO_PLAYER)) {
        if (G(line, LN_FLAGS) & ML_SECRET) return 0;
        if (!(sp == 1 || sp == 32 || sp == 33 || sp == 34)) return 0;
    }
    // §1.2 step 3 / §2: effect; switches change texture only if something started (§1.2)
#define SW(cond, again) do { if (cond) P_ChangeSwitchTexture(line, again); } while (0)
    switch (sp) {
    // direct doors §5.4
    case 1: case 26: case 27: case 28: case 31: case 32: case 33: case 34: case 117: case 118:
        EV_VerticalDoor(line, thing); break;
    // switches, once
    case 7:   SW(EV_BuildStairs(line, BUILD8), 0); break;
    case 9:   SW(EV_DoDonut(line), 0); break;
    case 11:  P_ChangeSwitchTexture(line, 0); G_ExitLevel(); break;          // §2.5 exits
    case 14:  SW(EV_DoPlat(line, PLAT_RAISE_AND_CHANGE, 32), 0); break;
    case 15:  SW(EV_DoPlat(line, PLAT_RAISE_AND_CHANGE, 24), 0); break;
    case 18:  SW(EV_DoFloor(line, FLOOR_RAISE_TO_NEAREST), 0); break;
    case 20:  SW(EV_DoPlat(line, PLAT_RAISE_NEAREST_CHANGE, 0), 0); break;
    case 21:  SW(EV_DoPlat(line, PLAT_DOWN_WAIT_UP, 0), 0); break;
    case 23:  SW(EV_DoFloor(line, FLOOR_LOWER_TO_LOWEST), 0); break;
    case 29:  SW(EV_DoDoor(line, DOOR_NORMAL), 0); break;
    case 41:  SW(EV_DoCeiling(line, CEIL_LOWER_TO_FLOOR), 0); break;
    case 71:  SW(EV_DoFloor(line, FLOOR_TURBO_LOWER), 0); break;
    case 49:  SW(EV_DoCeiling(line, CEIL_CRUSH_AND_RAISE), 0); break;
    case 50:  SW(EV_DoDoor(line, DOOR_CLOSE), 0); break;
    case 51:  P_ChangeSwitchTexture(line, 0); G_SecretExitLevel(); break;
    case 55:  SW(EV_DoFloor(line, FLOOR_RAISE_CRUSH), 0); break;
    case 101: SW(EV_DoFloor(line, FLOOR_RAISE), 0); break;
    case 102: SW(EV_DoFloor(line, FLOOR_LOWER), 0); break;
    case 103: SW(EV_DoDoor(line, DOOR_OPEN), 0); break;
    case 111: SW(EV_DoDoor(line, DOOR_BLAZE_RAISE), 0); break;
    case 112: SW(EV_DoDoor(line, DOOR_BLAZE_OPEN), 0); break;
    case 113: SW(EV_DoDoor(line, DOOR_BLAZE_CLOSE), 0); break;
    case 122: SW(EV_DoPlat(line, PLAT_BLAZE_DWU, 0), 0); break;
    case 127: SW(EV_BuildStairs(line, TURBO16), 0); break;
    case 131: SW(EV_DoFloor(line, FLOOR_RAISE_TURBO), 0); break;
    case 133: case 135: case 137: SW(EV_DoLockedDoor(line, DOOR_BLAZE_OPEN, thing), 0); break;
    case 140: SW(EV_DoFloor(line, FLOOR_RAISE_512), 0); break;
    // buttons, again
    case 42:  SW(EV_DoDoor(line, DOOR_CLOSE), 1); break;
    case 43:  SW(EV_DoCeiling(line, CEIL_LOWER_TO_FLOOR), 1); break;
    case 45:  SW(EV_DoFloor(line, FLOOR_LOWER), 1); break;
    case 60:  SW(EV_DoFloor(line, FLOOR_LOWER_TO_LOWEST), 1); break;
    case 61:  SW(EV_DoDoor(line, DOOR_OPEN), 1); break;
    case 62:  SW(EV_DoPlat(line, PLAT_DOWN_WAIT_UP, 1), 1); break;
    case 63:  SW(EV_DoDoor(line, DOOR_NORMAL), 1); break;
    case 64:  SW(EV_DoFloor(line, FLOOR_RAISE), 1); break;
    case 65:  SW(EV_DoFloor(line, FLOOR_RAISE_CRUSH), 1); break;
    case 66:  SW(EV_DoPlat(line, PLAT_RAISE_AND_CHANGE, 24), 1); break;
    case 67:  SW(EV_DoPlat(line, PLAT_RAISE_AND_CHANGE, 32), 1); break;
    case 68:  SW(EV_DoPlat(line, PLAT_RAISE_NEAREST_CHANGE, 0), 1); break;
    case 69:  SW(EV_DoFloor(line, FLOOR_RAISE_TO_NEAREST), 1); break;
    case 70:  SW(EV_DoFloor(line, FLOOR_TURBO_LOWER), 1); break;
    case 114: SW(EV_DoDoor(line, DOOR_BLAZE_RAISE), 1); break;
    case 115: SW(EV_DoDoor(line, DOOR_BLAZE_OPEN), 1); break;
    case 116: SW(EV_DoDoor(line, DOOR_BLAZE_CLOSE), 1); break;
    case 123: SW(EV_DoPlat(line, PLAT_BLAZE_DWU, 0), 1); break;
    case 132: SW(EV_DoFloor(line, FLOOR_RAISE_TURBO), 1); break;
    case 99: case 134: case 136: SW(EV_DoLockedDoor(line, DOOR_BLAZE_OPEN, thing), 1); break;
    // §1.2: 138, 139 always change the texture
    case 138: EV_LightTurnOn(line, 255); P_ChangeSwitchTexture(line, 1); break;
    case 139: EV_LightTurnOn(line, 35);  P_ChangeSwitchTexture(line, 1); break;
    default: break;
    }
#undef SW
    return 1;   // §1.2 step 3: success in any case
}

// ======================= §3.2 standing in a special sector =======================
// Called by the player's turn (04 §9.2 step 6).  Checks the special itself, so it may be called
// for any sector.
void P_PlayerInSpecialSector(int32_t player) {
    int32_t mo = G(player, P_MO);
    int32_t sector = G(G(mo, MO_SUBSEC), SS_SECTOR);
    int sp = G(sector, SEC_SPECIAL);
    if (!sp) return;
    // §3.2: only if the body's z equals the floor exactly
    if (G(mo, MO_Z) != G(sector, SEC_FLOORH)) return;
    int ironfeet = G(player, P_POWERS + 3);
    switch (sp) {
    case 5:   // 10 damage, suit protects
        if (!ironfeet && !(leveltime & 31)) P_DamageMobj(mo, 0, 0, 10);
        break;
    case 7:   // 5 damage, suit protects
        if (!ironfeet && !(leveltime & 31)) P_DamageMobj(mo, 0, 0, 5);
        break;
    case 4: case 16:   // 20 damage; with a suit one draw every tic, suit fails below 5
        if (!ironfeet || P_Random() < 5) {
            if (!(leveltime & 31)) P_DamageMobj(mo, 0, 0, 20);
        }
        break;
    case 9:   // secret found
        S(player, P_SECRETCOUNT, G(player, P_SECRETCOUNT) + 1);
        S(sector, SEC_SPECIAL, 0);
        break;
    case 11:  // god mode off, 20 damage, exit at health <= 10
        S(player, P_CHEATS, G(player, P_CHEATS) & ~2);
        if (!(leveltime & 31)) P_DamageMobj(mo, 0, 0, 20);
        if (G(player, P_HEALTH) <= 10) G_ExitLevel();
        break;
    default:
        I_Error("P_PlayerInSpecialSector: unknown special %d", sp);
    }
}

// ======================= §1 step 3: end of the tic =======================
void P_UpdateSpecials(void) {
    // §12 step 1 / §1 step 3: level timer
    if (levelTimer) {
        levelTimeCount--;
        if (!levelTimeCount) G_ExitLevel();
    }
    // §11.1 animated textures and flats: f + (leveltime/8 + p) mod n
    for (int a = 0; a < numanims; a++) {
        int32_t an = ANIMDEF_BASE + a * ANIM_SIZE;
        int base = G(an, AN_BASEPIC), n = G(an, AN_NUMPICS);
        for (int i = base; i < base + n; i++) {
            int pic = base + ((leveltime / 8 + i) % n);
            if (G(an, AN_ISTEX)) WR(TEXTRANS_BASE + i, pic);
            else WR(FLATTRANS_BASE + i, pic);
        }
    }
    // §11.2 scrolling walls: front side x offset + 1 unit while the special is still 48
    for (int i = 0; i < numscrolls; i++) {
        int32_t line = RD(SCROLL_BASE + i);
        if (G(line, LN_SPECIAL) == 48) {
            int32_t side = G(line, LN_SIDE0);
            S(side, SD_TEXOFS, (uint32_t)G(side, SD_TEXOFS) + FRACUNIT);
        }
    }
    // §10 switches that return
    P_UpdateButtons();
}

// ======================= §12 start of a level =======================
void P_SpawnSpecials(void) {
    // step 1: level timer
    if (timelimit > 0 && deathmatch) {
        levelTimer = 1;
        levelTimeCount = timelimit * 60 * 35;
    } else {
        levelTimer = 0;
    }
    // step 2: sectors in map order (§3.1); 1..4 make one draw each
    for (int i = 0; i < numsectors; i++) {
        int32_t sec = SECP(i);
        switch (G(sec, SEC_SPECIAL)) {
        case 1:  P_SpawnLightFlash(sec); break;
        case 2:  P_SpawnStrobeFlash(sec, 15, 0); break;
        case 3:  P_SpawnStrobeFlash(sec, 35, 0); break;
        case 4:  P_SpawnStrobeFlash(sec, 15, 0); S(sec, SEC_SPECIAL, 4); break;
        case 8:  P_SpawnGlowingLight(sec); break;
        case 9:  totalsecret++; break;
        case 10: P_SpawnDoorCloseIn30(sec); break;
        case 12: P_SpawnStrobeFlash(sec, 35, 1); break;
        case 13: P_SpawnStrobeFlash(sec, 15, 1); break;
        case 14: P_SpawnDoorRaiseIn5Mins(sec); break;
        case 17: P_SpawnFireFlicker(sec); break;
        default: break;
        }
    }
    // step 3: lines with special 48 (§11.2); more than 64 is fatal
    numscrolls = 0;
    for (int i = 0; i < numlines; i++) {
        int32_t line = LINEP(i);
        if (G(line, LN_SPECIAL) == 48) {
            if (numscrolls >= MAXLINEANIMS) I_Error("P_SpawnSpecials: too many scrolling walls");
            WR(SCROLL_BASE + numscrolls, line);
            numscrolls++;
        }
    }
    // step 4: lists of ceilings and lifts, returning switches emptied
    P_ClearActiveCeilings();
    P_ClearActivePlats();
    P_ClearButtons();
}

// ======================= §11.1 animation table at boot =======================
// ANIMDEF_BASE records: istexture, picnum (last), basepic (first), numpics.
// Also sets TEXTRANS/FLATTRANS to identity (harmless if r_data.c already did).
void P_InitPicAnims(void) {
    for (int i = 0; i < numtextures; i++) WR(TEXTRANS_BASE + i, i);
    for (int i = 0; i < numflats; i++) WR(FLATTRANS_BASE + i, i);
    numanims = 0;
    for (int a = 0; a < NUMANIMS; a++) {
        int istex = animdefs[a][0];
        uint32_t f0 = animdefs[a][2], f1 = animdefs[a][3], l0 = animdefs[a][4], l1 = animdefs[a][5];
        int picnum, basepic;
        if (istex) {
            if (R_CheckTextureNumForName(f0, f1) == -1) continue;     // cycle left out
            picnum = R_CheckTextureNumForName(l0, l1);
            basepic = R_CheckTextureNumForName(f0, f1);
            if (picnum == -1) I_Error("P_InitPicAnims: missing last texture");
        } else {
            if (W_CheckNumForName(f0, f1) == -1) continue;            // no lump of this name
            picnum = R_CheckFlatNumForName(l0, l1);
            basepic = R_CheckFlatNumForName(f0, f1);
            if (picnum == -1 || basepic == -1) I_Error("P_InitPicAnims: missing flat");
        }
        int numpics = picnum - basepic + 1;
        if (numpics < 2) I_Error("P_InitPicAnims: bad cycle");
        if (numanims >= MAXANIMS) I_Error("P_InitPicAnims: too many cycles");
        int32_t an = ANIMDEF_BASE + numanims * ANIM_SIZE;
        S(an, AN_ISTEX, istex); S(an, AN_PICNUM, picnum); S(an, AN_BASEPIC, basepic); S(an, AN_NUMPICS, numpics);
        numanims++;
    }
}

// ======================= mover dispatch =======================
void T_RunMover(int32_t th) {
    switch (G(th, TH_KIND)) {
    case TK_DOOR:    T_VerticalDoor(th); break;
    case TK_FLOOR:   T_MoveFloor(th); break;
    case TK_CEILING: T_MoveCeiling(th); break;
    case TK_PLAT:    T_PlatRaise(th); break;
    case TK_FLASH:   T_LightFlash(th); break;
    case TK_STROBE:  T_StrobeFlash(th); break;
    case TK_GLOW:    T_Glow(th); break;
    case TK_FIRE:    T_FireFlicker(th); break;
    default: break;
    }
}

// New mover in the pool, linked last (order of creation).  All other fields are 0 (§0.4, #25).
int32_t P_NewMover(int kind, int32_t sec) {
    int32_t th = TH_Alloc();
    S(th, TH_KIND, kind);
    P_AddThinker(th);
    S(th, MV_SECTOR, sec);
    return th;
}
