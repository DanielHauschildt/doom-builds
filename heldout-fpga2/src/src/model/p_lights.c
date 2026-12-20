// p_lights.c -- chapter 08 §4: changing lights and the light rules of lines.
// C reference model (testbench only).  GPLv2.
//
// REGISTERS: none
#include "game.h"

#define STROBEBRIGHT 5
#define GLOWSPEED    8

// §4: the light is stored in 16 bits with a sign.
static inline void set_light(int32_t sec, int v) { S(sec, SEC_LIGHT, (int16_t)v); }

// ======================= §4.1 broken light =======================
void T_LightFlash(int32_t f) {
    int32_t sec = G(f, MV_SECTOR);
    S(f, LT_COUNT, G(f, LT_COUNT) - 1);
    if (G(f, LT_COUNT)) return;
    if (G(sec, SEC_LIGHT) == G(f, LT_MAXLIGHT)) {
        set_light(sec, G(f, LT_MINLIGHT));
        S(f, LT_COUNT, (P_Random() & G(f, LT_MINTIME)) + 1);
    } else {
        set_light(sec, G(f, LT_MAXLIGHT));
        S(f, LT_COUNT, (P_Random() & G(f, LT_MAXTIME)) + 1);
    }
}

void P_SpawnLightFlash(int32_t sec) {
    S(sec, SEC_SPECIAL, 0);                    // nothing special about it during gameplay
    int32_t f = P_NewMover(TK_FLASH, sec);
    S(f, LT_MAXLIGHT, G(sec, SEC_LIGHT));
    S(f, LT_MINLIGHT, P_FindMinSurroundingLight(sec, G(sec, SEC_LIGHT)));
    S(f, LT_MAXTIME, 64);
    S(f, LT_MINTIME, 7);
    S(f, LT_COUNT, (P_Random() & 64) + 1);     // 1 or 65
}

// ======================= §4.2 strobe =======================
void T_StrobeFlash(int32_t f) {
    int32_t sec = G(f, MV_SECTOR);
    S(f, LT_COUNT, G(f, LT_COUNT) - 1);
    if (G(f, LT_COUNT)) return;
    if (G(sec, SEC_LIGHT) == G(f, LT_MINLIGHT)) {
        set_light(sec, G(f, LT_MAXLIGHT));
        S(f, LT_COUNT, G(f, LT_MAXTIME));      // bright time
    } else {
        set_light(sec, G(f, LT_MINLIGHT));
        S(f, LT_COUNT, G(f, LT_MINTIME));      // dark time
    }
}

void P_SpawnStrobeFlash(int32_t sec, int darktime, int inSync) {
    int32_t f = P_NewMover(TK_STROBE, sec);
    S(f, LT_MINTIME, darktime);
    S(f, LT_MAXTIME, STROBEBRIGHT);
    S(f, LT_MAXLIGHT, G(sec, SEC_LIGHT));
    S(f, LT_MINLIGHT, P_FindMinSurroundingLight(sec, G(sec, SEC_LIGHT)));
    if (G(f, LT_MINLIGHT) == G(f, LT_MAXLIGHT)) S(f, LT_MINLIGHT, 0);
    S(sec, SEC_SPECIAL, 0);
    if (!inSync) S(f, LT_COUNT, (P_Random() & 7) + 1);
    else S(f, LT_COUNT, 1);
}

// §4.5 slow strobe (17): only sectors without an attached mover
int EV_StartLightStrobing(int32_t line) {
    int secnum = -1;
    while ((secnum = P_FindSectorFromTag(G(line, LN_TAG), secnum)) >= 0) {
        int32_t sec = SECP(secnum);
        if (G(sec, SEC_SPECDATA)) continue;
        P_SpawnStrobeFlash(sec, 35, 0);
    }
    return 0;
}

// ======================= §4.3 fire flicker =======================
void T_FireFlicker(int32_t f) {
    int32_t sec = G(f, MV_SECTOR);
    S(f, LT_COUNT, G(f, LT_COUNT) - 1);
    if (G(f, LT_COUNT)) return;
    int amount = (P_Random() & 3) * 16;
    if (G(sec, SEC_LIGHT) - amount < G(f, LT_MINLIGHT)) set_light(sec, G(f, LT_MINLIGHT));
    else set_light(sec, G(f, LT_MAXLIGHT) - amount);
    S(f, LT_COUNT, 4);
}

void P_SpawnFireFlicker(int32_t sec) {
    S(sec, SEC_SPECIAL, 0);
    int32_t f = P_NewMover(TK_FIRE, sec);
    S(f, LT_MAXLIGHT, G(sec, SEC_LIGHT));
    S(f, LT_MINLIGHT, P_FindMinSurroundingLight(sec, G(sec, SEC_LIGHT)) + 16);
    S(f, LT_COUNT, 4);
}

// ======================= §4.4 glow =======================
void T_Glow(int32_t g) {
    int32_t sec = G(g, MV_SECTOR);
    switch (G(g, LT_DIR)) {
    case -1:
        set_light(sec, G(sec, SEC_LIGHT) - GLOWSPEED);
        if (G(sec, SEC_LIGHT) <= G(g, LT_MINLIGHT)) {
            set_light(sec, G(sec, SEC_LIGHT) + GLOWSPEED);
            S(g, LT_DIR, 1);
        }
        break;
    case 1:
        set_light(sec, G(sec, SEC_LIGHT) + GLOWSPEED);
        if (G(sec, SEC_LIGHT) >= G(g, LT_MAXLIGHT)) {
            set_light(sec, G(sec, SEC_LIGHT) - GLOWSPEED);
            S(g, LT_DIR, -1);
        }
        break;
    }
}

void P_SpawnGlowingLight(int32_t sec) {
    int32_t g = P_NewMover(TK_GLOW, sec);
    S(g, LT_MINLIGHT, P_FindMinSurroundingLight(sec, G(sec, SEC_LIGHT)));
    S(g, LT_MAXLIGHT, G(sec, SEC_LIGHT));
    S(g, LT_DIR, -1);
    S(sec, SEC_SPECIAL, 0);
}

// ======================= §4.5 light rules of lines =======================
// 104: each tagged sector gets its darkest light (later sectors see earlier changes)
int EV_TurnTagLightsOff(int32_t line) {
    int tag = G(line, LN_TAG);
    for (int j = 0; j < numsectors; j++) {
        int32_t sec = SECP(j);
        if (G(sec, SEC_TAG) != tag) continue;
        int min = G(sec, SEC_LIGHT);
        int n = G(sec, SEC_LINECOUNT);
        for (int i = 0; i < n; i++) {
            int32_t t = getNextSector(P_SectorLine(sec, i), sec);
            if (!t) continue;
            if (G(t, SEC_LIGHT) < min) min = G(t, SEC_LIGHT);
        }
        set_light(sec, min);
    }
    return 1;
}

// 12/80 (bright 0), 13/81/138 (255), 35/79/139 (35).  With bright 0 the first non-zero value
// found stays for all later tagged sectors (kept mistake).
int EV_LightTurnOn(int32_t line, int bright) {
    int tag = G(line, LN_TAG);
    for (int i = 0; i < numsectors; i++) {
        int32_t sec = SECP(i);
        if (G(sec, SEC_TAG) != tag) continue;
        if (!bright) {
            int n = G(sec, SEC_LINECOUNT);
            for (int j = 0; j < n; j++) {
                int32_t t = getNextSector(P_SectorLine(sec, j), sec);
                if (!t) continue;
                if (G(t, SEC_LIGHT) > bright) bright = G(t, SEC_LIGHT);
            }
        }
        set_light(sec, bright);
    }
    return 1;
}
