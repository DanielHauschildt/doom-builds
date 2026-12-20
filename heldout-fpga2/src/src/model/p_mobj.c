// p_mobj.c -- ch 04 (except §9 player think and §7.4 starting values): states, creating and
// removing objects, an object's turn, movement, coming back, missiles, puffs, blood, player bodies.
// C reference model (testbench only). GPLv2.
//
// REGISTERS (globals defined here):
//   iquehead, iquetail   game.h: list of items to come back (04 §8.2), records at ITEMQUE_BASE
#include "game.h"

int iquehead, iquetail;

// state numbers used here (states.json)
enum {
    WS_PLAY = 149,            // `player`
    WS_PLAY_RUN1 = 150,       // `player chase 1` .. 153 `player chase 4`
    WS_BLOOD2 = 91,           // `blood 2`
    WS_BLOOD3 = 92,           // `blood 3`
    WS_PUFF3 = 95,            // `bullet puff 3`
};
#define ITEMQUESIZE   128     // ring of 128 places, so at most 127 wait (04 §8.2)
#define SK_NIGHTMARE  4
#define VIEWHEIGHT    (41 * FRACUNIT)
#define MAXMOVE       (30 * FRACUNIT)
#define STOPSPEED     0x1000
#define FRICTION      0xE800
#define GRAVITY       FRACUNIT
#define FLOATSPEED    (4 * FRACUNIT)
#define CF_NOMOMENTUM_BIT 4   // P_CHEATS bit: the "no momentum" mark (only a saved game sets it)
#define STATE_CHAIN_LIMIT 100000   // zero-duration states entered at one go before it counts as endless

static inline int32_t sp_fixed(int32_t v16) { return (int32_t)((uint32_t)v16 << FRACBITS); }   // map units -> fixed
static inline angle_t map_angle(int32_t deg) { return ANG45 * (uint32_t)(deg / 45); }   // 04 §5.2 step 13

// spread n (00 §3): two draws, (first - second) * 2^n
static int32_t spread(int n) { int a = P_Random(); int b = P_Random(); return (int32_t)((uint32_t)(a - b) << n); }

// first type with this thing number, or -1 (04 §5.2 step 6)
static int type_for_thing_number(int32_t num) {
    for (int i = 0; i < NUMMOBJTYPES; i++) if (mobjinfo[i][MI_THING_NUMBER] == num) return i;
    return -1;
}

static int is_removed(int32_t mo) { return G(mo, TH_KIND) == TK_REMOVED; }

// ======================= 04 §2 entering a state =======================
int P_SetMobjState(int32_t mo, int state) {
    int chain = 0;
    do {
        if (state == 0) {                                  // step 1: state 0 removes the object
            S(mo, MO_STATE, 0);
            P_RemoveMobj(mo);
            return 0;
        }
        if (state < 0 || state >= NUMSTATES) I_Error("P_SetMobjState: bad state %d", state);
        if (++chain > STATE_CHAIN_LIMIT) I_Error("P_SetMobjState: endless chain of zero-duration states (%d)", state);
        // step 2
        S(mo, MO_STATE, state);
        S(mo, MO_TICS, states[state][ST_TICS]);
        S(mo, MO_SPRITE, states[state][ST_SPRITE]);
        S(mo, MO_FRAME, states[state][ST_FRAME]);
        // step 3
        if (states[state][ST_ACTION]) P_CallAction(states[state][ST_ACTION], mo);
        // step 4: next state of the state of step 2, duration read after the action
        state = states[state][ST_NEXT];
    } while (!G(mo, MO_TICS));
    return 1;
}

// ======================= 04 §3.1 creating =======================
int32_t P_SpawnMobj(fixed_t x, fixed_t y, fixed_t z, int type) {
    int32_t mo = TH_Alloc();                               // zeroed: everything else 0 or none
    S(mo, TH_KIND, TK_MOBJ);
    S(mo, MO_TYPE, type);
    S(mo, MO_X, x); S(mo, MO_Y, y);
    // step 1
    S(mo, MO_RADIUS, mobjinfo[type][MI_RADIUS]);
    S(mo, MO_HEIGHT, mobjinfo[type][MI_HEIGHT]);
    S(mo, MO_FLAGS, mobjinfo[type][MI_FLAGS]);
    S(mo, MO_HEALTH, mobjinfo[type][MI_HEALTH]);
    // step 2
    if (gameskill != SK_NIGHTMARE) S(mo, MO_REACTION, mobjinfo[type][MI_REACTION_TIME]);
    // step 3: the one draw of every creation
    S(mo, MO_LASTLOOK, P_Random() % 4);
    // step 4: first state, its action does not run
    int st = mobjinfo[type][MI_FIRST_STATE];
    S(mo, MO_STATE, st);
    S(mo, MO_TICS, states[st][ST_TICS]);
    S(mo, MO_SPRITE, states[st][ST_SPRITE]);
    S(mo, MO_FRAME, states[st][ST_FRAME]);
    // step 5
    P_SetThingPosition(mo);
    int32_t sec = G(mo, MO_SECTOR);
    S(mo, MO_FLOORZ, G(sec, SEC_FLOORH));
    S(mo, MO_CEILZ, G(sec, SEC_CEILH));
    // step 6
    if (z == ONFLOORZ) S(mo, MO_Z, G(mo, MO_FLOORZ));
    else if (z == ONCEILINGZ) S(mo, MO_Z, G(mo, MO_CEILZ) - mobjinfo[type][MI_HEIGHT]);
    else S(mo, MO_Z, z);
    P_AddThinker(mo);                                      // comes last in the order of creation
    return mo;
}

// ======================= 04 §3.2 removing =======================
void P_RemoveMobj(int32_t mo) {
    int32_t flags = G(mo, MO_FLAGS);
    int type = G(mo, MO_TYPE);
    // step 1: items to come back
    if ((flags & MF_PICKUP) && !(flags & MF_DROPPED) &&
        type != MT_INVULNERABILITY && type != MT_PARTIAL_INVISIBILITY) {
        int32_t q = ITEMQUE_BASE + iquehead * 8;
        S(q, ST_X, G(mo, MO_SP_X)); S(q, ST_Y, G(mo, MO_SP_Y)); S(q, ST_ANGLE, G(mo, MO_SP_ANGLE));
        S(q, ST_TYPE, G(mo, MO_SP_TYPE)); S(q, ST_OPTIONS, G(mo, MO_SP_OPTIONS));
        S(q, ST_VALID, leveltime);                         // time removed
        iquehead = (iquehead + 1) & (ITEMQUESIZE - 1);
        if (iquehead == iquetail) iquetail = (iquetail + 1) & (ITEMQUESIZE - 1);   // oldest dropped
    }
    P_UnsetThingPosition(mo);                              // step 2
    S_StopSound(mo);                                       // step 3
    P_RemoveThinker(mo);                                   // step 4
}

// ======================= 04 §6 missiles, puffs, blood =======================
static void shorten_duration(int32_t mo) {
    S(mo, MO_TICS, G(mo, MO_TICS) - (P_Random() & 3));
    if (G(mo, MO_TICS) < 1) S(mo, MO_TICS, 1);
}

// 04 §6.1
void P_ExplodeMissile(int32_t mo) {
    S(mo, MO_MOMX, 0); S(mo, MO_MOMY, 0); S(mo, MO_MOMZ, 0);
    P_SetMobjState(mo, mobjinfo[G(mo, MO_TYPE)][MI_DEATH_STATE]);   // rocket's blast happens here
    shorten_duration(mo);
    S(mo, MO_FLAGS, G(mo, MO_FLAGS) & ~MF_MISSILE);
    int snd = mobjinfo[G(mo, MO_TYPE)][MI_DEATH_SOUND];
    if (snd) S_StartSound(mo, snd);
}

// 04 §6.2 launch check
void P_CheckMissileSpawn(int32_t th) {
    shorten_duration(th);
    S(th, MO_X, G(th, MO_X) + (G(th, MO_MOMX) >> 1));
    S(th, MO_Y, G(th, MO_Y) + (G(th, MO_MOMY) >> 1));
    S(th, MO_Z, G(th, MO_Z) + (G(th, MO_MOMZ) >> 1));
    if (!P_TryMove(th, G(th, MO_X), G(th, MO_Y))) P_ExplodeMissile(th);
}

// 04 §6.2 a monster's missile
int32_t P_SpawnMissile(int32_t source, int32_t dest, int type) {
    int32_t th = P_SpawnMobj(G(source, MO_X), G(source, MO_Y), G(source, MO_Z) + 32 * FRACUNIT, type);
    int snd = mobjinfo[type][MI_SEE_SOUND];
    if (snd) S_StartSound(th, snd);
    S(th, MO_TARGET, source);
    // dest 0 (a mancubus volley without a target): an unshadowed object at x 0, y 0, z 0
    fixed_t dx = dest ? G(dest, MO_X) : 0, dy = dest ? G(dest, MO_Y) : 0, dz = dest ? G(dest, MO_Z) : 0;
    angle_t an = R_PointToAngle2(G(source, MO_X), G(source, MO_Y), dx, dy);
    if (dest && (G(dest, MO_FLAGS) & MF_SHADOWED)) an += (uint32_t)spread(20);
    S(th, MO_ANGLE, an);
    an >>= ANGLETOFINESHIFT;
    int32_t speed = mobjinfo[type][MI_SPEED];
    S(th, MO_MOMX, FixedMul(speed, finecosine(an)));
    S(th, MO_MOMY, FixedMul(speed, finesine(an)));
    int32_t dist = P_AproxDistance(dx - G(source, MO_X), dy - G(source, MO_Y));
    if (speed == 0) I_Error("P_SpawnMissile: type %d has speed 0", type);
    dist = dist / speed;
    if (dist < 1) dist = 1;
    S(th, MO_MOMZ, (dz - G(source, MO_Z)) / dist);   // monster's z, cut toward zero
    P_CheckMissileSpawn(th);
    return th;
}

// 04 §6.2 a player's missile
void P_SpawnPlayerMissile(int32_t source, int type) {
    angle_t an = (uint32_t)G(source, MO_ANGLE);
    fixed_t slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT);
    if (!linetarget) {
        an += 1u << 26;                                     // 5.625 degrees counter-clockwise
        slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT);
        if (!linetarget) {
            an -= 2u << 26;                                 // 5.625 degrees clockwise of the own angle
            slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT);
        }
        if (!linetarget) {
            an = (uint32_t)G(source, MO_ANGLE);
            slope = 0;
        }
    }
    int32_t th = P_SpawnMobj(G(source, MO_X), G(source, MO_Y), G(source, MO_Z) + 32 * FRACUNIT, type);
    int snd = mobjinfo[type][MI_SEE_SOUND];
    if (snd) S_StartSound(th, snd);
    S(th, MO_TARGET, source);
    S(th, MO_ANGLE, an);
    int32_t speed = mobjinfo[type][MI_SPEED];
    S(th, MO_MOMX, FixedMul(speed, finecosine(an >> ANGLETOFINESHIFT)));
    S(th, MO_MOMY, FixedMul(speed, finesine(an >> ANGLETOFINESHIFT)));
    S(th, MO_MOMZ, FixedMul(speed, slope));
    P_CheckMissileSpawn(th);
}

// 04 §6.3
void P_SpawnPuff(fixed_t x, fixed_t y, fixed_t z) {
    z += spread(10);
    int32_t th = P_SpawnMobj(x, y, z, MT_BULLET_PUFF);
    S(th, MO_MOMZ, FRACUNIT);
    shorten_duration(th);
    if (attackrange == 64 * FRACUNIT) P_SetMobjState(th, WS_PUFF3);   // fist: no spark
}

// 04 §6.4
void P_SpawnBlood(fixed_t x, fixed_t y, fixed_t z, int damage) {
    z += spread(10);
    int32_t th = P_SpawnMobj(x, y, z, MT_BLOOD);
    S(th, MO_MOMZ, 2 * FRACUNIT);
    shorten_duration(th);
    if (damage <= 12 && damage >= 9) P_SetMobjState(th, WS_BLOOD2);
    else if (damage < 9) P_SetMobjState(th, WS_BLOOD3);
}

// ======================= 04 §4.1 sideways movement =======================
static void P_XYMovement(int32_t mo) {
    // the end of a charge
    if (!G(mo, MO_MOMX) && !G(mo, MO_MOMY)) {
        if (G(mo, MO_FLAGS) & MF_CHARGING) {
            S(mo, MO_FLAGS, G(mo, MO_FLAGS) & ~MF_CHARGING);
            S(mo, MO_MOMX, 0); S(mo, MO_MOMY, 0); S(mo, MO_MOMZ, 0);
            P_SetMobjState(mo, mobjinfo[G(mo, MO_TYPE)][MI_FIRST_STATE]);
        }
        return;
    }
    int32_t player = G(mo, MO_PLAYER);                       // "has a player" as at the start
    // limit the momentum (stored)
    if (G(mo, MO_MOMX) > MAXMOVE) S(mo, MO_MOMX, MAXMOVE);
    else if (G(mo, MO_MOMX) < -MAXMOVE) S(mo, MO_MOMX, -MAXMOVE);
    if (G(mo, MO_MOMY) > MAXMOVE) S(mo, MO_MOMY, MAXMOVE);
    else if (G(mo, MO_MOMY) < -MAXMOVE) S(mo, MO_MOMY, -MAXMOVE);
    fixed_t xmove = G(mo, MO_MOMX), ymove = G(mo, MO_MOMY);
    do {
        fixed_t ptryx, ptryy;
        if (xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2) {    // only positive values count
            ptryx = G(mo, MO_X) + xmove / 2;                 // half, cut toward zero
            ptryy = G(mo, MO_Y) + ymove / 2;
            xmove >>= 1;                                     // second step: halved, rounded down
            ymove >>= 1;
        } else {
            ptryx = G(mo, MO_X) + xmove;
            ptryy = G(mo, MO_Y) + ymove;
            xmove = ymove = 0;
        }
        if (!P_TryMove(mo, ptryx, ptryy)) {
            if (G(mo, MO_PLAYER)) {
                P_SlideMove(mo);                             // also an extra body
            } else if (G(mo, MO_FLAGS) & MF_MISSILE) {
                // sky wall: the ceiling line of the failed attempt has a back sector with sky ceiling
                if (ceilingline && G(ceilingline, LN_BACKSEC) &&
                    G(G(ceilingline, LN_BACKSEC), SEC_CEILPIC) == skyflatnum) {
                    P_RemoveMobj(mo);                        // vanishes, no sound; turn ends
                    return;
                }
                P_ExplodeMissile(mo);
            } else {
                S(mo, MO_MOMX, 0); S(mo, MO_MOMY, 0);
            }
        }
    } while (xmove || ymove);

    // slowing down: first row that fits
    if (player && (G(player, P_CHEATS) & CF_NOMOMENTUM_BIT)) {
        S(mo, MO_MOMX, 0); S(mo, MO_MOMY, 0);
        return;
    }
    if (G(mo, MO_FLAGS) & (MF_MISSILE | MF_CHARGING)) return;
    if (G(mo, MO_Z) > G(mo, MO_FLOORZ)) return;
    if (G(mo, MO_FLAGS) & MF_CORPSE) {
        fixed_t mx = G(mo, MO_MOMX), my = G(mo, MO_MOMY);
        if (mx > FRACUNIT / 4 || mx < -FRACUNIT / 4 || my > FRACUNIT / 4 || my < -FRACUNIT / 4) {
            // sector of its center = the sector it was last linked in
            if (G(mo, MO_FLOORZ) != G(G(G(mo, MO_SUBSEC), SS_SECTOR), SEC_FLOORH)) return;
        }
    }
    fixed_t mx = G(mo, MO_MOMX), my = G(mo, MO_MOMY);
    if (mx > -STOPSPEED && mx < STOPSPEED && my > -STOPSPEED && my < STOPSPEED &&
        (!player || (G(player, P_CMD_FWD) == 0 && G(player, P_CMD_SIDE) == 0))) {
        if (player) {
            int32_t body = G(player, P_MO);
            if ((uint32_t)(G(body, MO_STATE) - WS_PLAY_RUN1) < 4) P_SetMobjState(body, WS_PLAY);
        }
        S(mo, MO_MOMX, 0); S(mo, MO_MOMY, 0);
    } else {
        S(mo, MO_MOMX, FixedMul(mx, FRICTION));
        S(mo, MO_MOMY, FixedMul(my, FRICTION));
    }
}

// ======================= 04 §4.2 vertical movement =======================
static void charging_reverse(int32_t mo) {
    if (G(mo, MO_FLAGS) & MF_CHARGING) S(mo, MO_MOMZ, -G(mo, MO_MOMZ));
}

static void P_ZMovement(int32_t mo) {
    int32_t player = G(mo, MO_PLAYER);
    // step 1: steps up
    if (player && G(mo, MO_Z) < G(mo, MO_FLOORZ)) {
        S(player, P_VIEWHEIGHT, G(player, P_VIEWHEIGHT) - (G(mo, MO_FLOORZ) - G(mo, MO_Z)));
        S(player, P_DELTAVH, (VIEWHEIGHT - G(player, P_VIEWHEIGHT)) >> 3);
    }
    // step 2
    S(mo, MO_Z, G(mo, MO_Z) + G(mo, MO_MOMZ));
    // step 3: floating toward the target (uses its OWN height: original mistake kept)
    int32_t target = G(mo, MO_TARGET);
    if ((G(mo, MO_FLAGS) & MF_FLOATS) && target) {
        if (!(G(mo, MO_FLAGS) & MF_CHARGING) && !(G(mo, MO_FLAGS) & MF_ADJUSTING_HEIGHT)) {
            fixed_t dist = P_AproxDistance(G(mo, MO_X) - G(target, MO_X), G(mo, MO_Y) - G(target, MO_Y));
            fixed_t delta = (G(target, MO_Z) + (G(mo, MO_HEIGHT) >> 1)) - G(mo, MO_Z);
            fixed_t d3 = (int32_t)((uint32_t)delta * 3u);
            if (delta < 0 && dist < (int32_t)(0u - (uint32_t)d3)) S(mo, MO_Z, G(mo, MO_Z) - FLOATSPEED);
            else if (delta > 0 && dist < d3) S(mo, MO_Z, G(mo, MO_Z) + FLOATSPEED);
        }
    }
    // step 4: on or below the floor
    if (G(mo, MO_Z) <= G(mo, MO_FLOORZ)) {
        if (is_ultimate) charging_reverse(mo);             // 4.1 (16 §16.5.1): Ultimate Doom
        if (G(mo, MO_MOMZ) < 0) {                          // 4.2
            if (player && G(mo, MO_MOMZ) < -GRAVITY * 8) {
                S(player, P_DELTAVH, G(mo, MO_MOMZ) >> 3);
                S_StartSound(mo, SFX_OOF);
            }
            S(mo, MO_MOMZ, 0);
        }
        S(mo, MO_Z, G(mo, MO_FLOORZ));                     // 4.3
        if (!is_ultimate) charging_reverse(mo);            // 4.4: Doom II 1.9
        if ((G(mo, MO_FLAGS) & MF_MISSILE) && !(G(mo, MO_FLAGS) & MF_NO_CLIPPING)) {   // 4.5
            P_ExplodeMissile(mo);
            return;
        }
    } else if (!(G(mo, MO_FLAGS) & MF_NO_GRAVITY)) {       // step 5: in the air
        if (G(mo, MO_MOMZ) == 0) S(mo, MO_MOMZ, -GRAVITY * 2);
        else S(mo, MO_MOMZ, G(mo, MO_MOMZ) - GRAVITY);
    }
    // step 6: at the ceiling
    if (G(mo, MO_Z) + G(mo, MO_HEIGHT) > G(mo, MO_CEILZ)) {
        if (G(mo, MO_MOMZ) > 0) S(mo, MO_MOMZ, 0);
        S(mo, MO_Z, G(mo, MO_CEILZ) - G(mo, MO_HEIGHT));
        charging_reverse(mo);
        if ((G(mo, MO_FLAGS) & MF_MISSILE) && !(G(mo, MO_FLAGS) & MF_NO_CLIPPING)) {
            P_ExplodeMissile(mo);
            return;
        }
    }
}

// ======================= 04 §8.1 monsters come back =======================
static void P_NightmareRespawn(int32_t mobj) {
    // (steps 1..4 are in P_MobjThinker)
    fixed_t x = sp_fixed(G(mobj, MO_SP_X)), y = sp_fixed(G(mobj, MO_SP_Y));
    if (!P_CheckPosition(mobj, x, y)) return;              // step 5 (gap not tested)
    // step 6: fog at the old place
    int32_t sec = G(R_PointInSubsector(G(mobj, MO_X), G(mobj, MO_Y)), SS_SECTOR);
    int32_t mo = P_SpawnMobj(G(mobj, MO_X), G(mobj, MO_Y), G(sec, SEC_FLOORH), MT_TELEPORT_FOG);
    S_StartSound(mo, SFX_TELEPT);
    // step 7: fog at the map entry
    sec = G(R_PointInSubsector(x, y), SS_SECTOR);
    mo = P_SpawnMobj(x, y, G(sec, SEC_FLOORH), MT_TELEPORT_FOG);
    S_StartSound(mo, SFX_TELEPT);
    // step 8
    int type = G(mobj, MO_TYPE);
    fixed_t z = (mobjinfo[type][MI_FLAGS] & MF_HANGS_FROM_CEILING) ? ONCEILINGZ : ONFLOORZ;
    mo = P_SpawnMobj(x, y, z, type);
    S(mo, MO_SP_X, G(mobj, MO_SP_X)); S(mo, MO_SP_Y, G(mobj, MO_SP_Y));
    S(mo, MO_SP_ANGLE, G(mobj, MO_SP_ANGLE)); S(mo, MO_SP_TYPE, G(mobj, MO_SP_TYPE));
    S(mo, MO_SP_OPTIONS, G(mobj, MO_SP_OPTIONS));
    S(mo, MO_ANGLE, map_angle(G(mobj, MO_SP_ANGLE)));
    if (G(mobj, MO_SP_OPTIONS) & 8) S(mo, MO_FLAGS, G(mo, MO_FLAGS) | MF_AMBUSH);
    S(mo, MO_REACTION, 18);                                 // step 9
    P_RemoveMobj(mobj);                                     // step 10
}

// ======================= 04 §4 an object's turn =======================
void P_MobjThinker(int32_t mo) {
    // step 1
    if (G(mo, MO_MOMX) || G(mo, MO_MOMY) || (G(mo, MO_FLAGS) & MF_CHARGING)) {
        P_XYMovement(mo);
        if (is_removed(mo)) return;
    }
    // step 2
    if (G(mo, MO_Z) != G(mo, MO_FLOORZ) || G(mo, MO_MOMZ)) {
        P_ZMovement(mo);
        if (is_removed(mo)) return;
    }
    // step 3: animation
    if (G(mo, MO_TICS) != -1) {
        S(mo, MO_TICS, G(mo, MO_TICS) - 1);
        if (!G(mo, MO_TICS))
            P_SetMobjState(mo, states[G(mo, MO_STATE)][ST_NEXT]);
        return;
    }
    // step 4: coming back to life (04 §8.1), only with duration -1
    if (!(G(mo, MO_FLAGS) & MF_COUNTS_AS_KILL)) return;
    if (!respawnmonsters) return;
    S(mo, MO_MOVECOUNT, G(mo, MO_MOVECOUNT) + 1);           // 8.1 step 1
    if (G(mo, MO_MOVECOUNT) < 12 * 35) return;              // step 2
    if (leveltime & 31) return;                             // step 3
    if (P_Random() > 4) return;                             // step 4
    P_NightmareRespawn(mo);
}

// ======================= 04 §7.1 a player's body at a start =======================
void P_SpawnPlayer(int32_t mt) {
    int type = G(mt, ST_TYPE);
    if (type < 1 || type > 4) return;                       // 05 §14.2: type 0 none; others undefined
    int pn = type - 1;
    int32_t p = PLAYERP(pn);
    if (!G(p, P_INGAME)) return;                            // not in the game: nothing
    if (G(p, P_STATE) == 2) G_PlayerReborn(pn);             // step 1: waits to be reborn
    // step 2
    int32_t mobj = P_SpawnMobj(sp_fixed(G(mt, ST_X)), sp_fixed(G(mt, ST_Y)), ONFLOORZ, MT_PLAYER);
    // step 3: color = player number x 67108864
    S(mobj, MO_FLAGS, (int32_t)((uint32_t)G(mobj, MO_FLAGS) + ((uint32_t)pn << 26)));
    // step 4
    S(mobj, MO_ANGLE, map_angle(G(mt, ST_ANGLE)));
    S(mobj, MO_PLAYER, p);
    S(mobj, MO_HEALTH, G(p, P_HEALTH));
    // step 5
    S(p, P_MO, mobj);
    // step 6
    S(p, P_STATE, 0);
    S(p, P_REFIRE, 0);
    S(p, P_MESSAGE, 0);
    S(p, P_DAMAGECOUNT, 0);
    S(p, P_BONUSCOUNT, 0);
    S(p, P_EXTRALIGHT, 0);
    S(p, P_FIXEDCMAP, 0);
    S(p, P_VIEWHEIGHT, VIEWHEIGHT);
    // step 7
    P_SetupPsprites(p);
    // step 8
    if (deathmatch) for (int i = 0; i < 6; i++) S(p, P_CARDS + i, 1);
    // step 9
    if (pn == consoleplayer) { ST_Start(); HU_Start(); }
}

// ======================= 04 §8.2 items come back =======================
void P_RespawnSpecials(void) {
    if (deathmatch != 2) return;                            // only in -altdeath
    if (iquehead == iquetail) return;
    int32_t q = ITEMQUE_BASE + iquetail * 8;                // only the oldest
    if (leveltime - G(q, ST_VALID) < 30 * 35) return;
    fixed_t x = sp_fixed(G(q, ST_X)), y = sp_fixed(G(q, ST_Y));
    // step 1
    int32_t sec = G(R_PointInSubsector(x, y), SS_SECTOR);
    int32_t mo = P_SpawnMobj(x, y, G(sec, SEC_FLOORH), MT_ITEM_FOG);
    S_StartSound(mo, SFX_ITMBK);
    // step 2
    int i = type_for_thing_number(G(q, ST_TYPE));
    if (i < 0) I_Error("P_RespawnSpecials: no type with thing number %d", G(q, ST_TYPE));
    // step 3
    fixed_t z = (mobjinfo[i][MI_FLAGS] & MF_HANGS_FROM_CEILING) ? ONCEILINGZ : ONFLOORZ;
    mo = P_SpawnMobj(x, y, z, i);
    S(mo, MO_SP_X, G(q, ST_X)); S(mo, MO_SP_Y, G(q, ST_Y)); S(mo, MO_SP_ANGLE, G(q, ST_ANGLE));
    S(mo, MO_SP_TYPE, G(q, ST_TYPE)); S(mo, MO_SP_OPTIONS, G(q, ST_OPTIONS));
    S(mo, MO_ANGLE, map_angle(G(q, ST_ANGLE)));
    // step 4
    iquetail = (iquetail + 1) & (ITEMQUESIZE - 1);
}
