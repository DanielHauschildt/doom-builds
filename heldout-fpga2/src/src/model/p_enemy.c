// p_enemy.c -- monsters (spec chapter 06) and the object action dispatcher. GPLv2.
// C reference model (testbench only); hardware-shaped, see README.md.
//
// REGISTERS (scalar globals of this file, needed by the Verilog):
//   soundtarget   int32  object ptr: the shooter whose noise is being spread (06 §1)
//   viletryx/y    fixed  the place one step ahead of the arch-vile (06 §6.6)
//   corpsehit     int32  object ptr: the corpse found by the arch-vile search (06 §6.6)
// Registers used from game.h: brain_switch, numbrainspots, brainspot_cur (06 §8), validcount,
//   numspechit, floatok, tmfloorz, bmaporg*, bmapwidth/height.
// XM used: BRAINTARG_BASE (32 Icon target spots).
#include "game.h"

static int32_t soundtarget;
static fixed_t viletryx, viletryy;
static int32_t corpsehit;

// ---------------- small helpers ----------------
#define INFO(mo, f) mobjinfo[G(mo, MO_TYPE)][f]
#define MELEERANGE   (64 * FRACUNIT)          // 06 §0.1 melee reach starts from 64 units
#define MISSILERANGE (2048 * FRACUNIT)        // 06 §0.1 gun range
#define SKULLSPEED   (20 * FRACUNIT)          // 06 §6.7
#define FATSPREAD    0x08000000u              // 06 §6.5 swing
#define TRACEANGLE   0x0C000000u              // 06 §6.4
#define FLOATSPEED   (4 * FRACUNIT)           // 06 §4.1
// MAXRADIUS, MAPBLOCKSHIFT: world.h

enum { DI_EAST = 0, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST, DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST,
       DI_NODIR };

// 06 §0.2 one step per direction (raw), 47000 on diagonals
static const fixed_t xspeed[8] = { FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000 };
static const fixed_t yspeed[8] = { 0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000 };
static const int opposite[9] = { DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST,
                                 DI_NORTH, DI_NORTHWEST, DI_NODIR };
static const int diags[4] = { DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST };

static int32_t mo_sector(int32_t mo) { return G(G(mo, MO_SUBSEC), SS_SECTOR); }
static int32_t iabs(int32_t v) { return v < 0 ? (int32_t)(0u - (uint32_t)v) : v; }   // MININT stays (x86 abs)
static int32_t sub(int32_t a, int32_t b) { return (int32_t)((uint32_t)a - (uint32_t)b); }
static int32_t add(int32_t a, int32_t b) { return (int32_t)((uint32_t)a + (uint32_t)b); }
// Values of an object that may be "none": a missing object reads as x 0, y 0, z 0, height 0,
// unshadowed (06 §6.5, 06 §8 cube without spot).
static fixed_t ox(int32_t mo) { return mo ? G(mo, MO_X) : 0; }
static fixed_t oy(int32_t mo) { return mo ? G(mo, MO_Y) : 0; }
static fixed_t oz(int32_t mo) { return mo ? G(mo, MO_Z) : 0; }
// Set x/y momentum from the object's angle and its type's speed (06 §6.4 step 5, §6.5).
static void mom_from_angle(int32_t mo) {
    uint32_t an = F(mo, MO_ANGLE) >> ANGLETOFINESHIFT;
    S(mo, MO_MOMX, FixedMul(INFO(mo, MI_SPEED), finecosine(an)));
    S(mo, MO_MOMY, FixedMul(INFO(mo, MI_SPEED), finesine(an)));
}
static int player_count_alive_any(void) {
    for (int i = 0; i < 4; i++)
        if (G(PLAYERP(i), P_INGAME) && G(PLAYERP(i), P_HEALTH) > 0) return 1;
    return 0;
}
// "no other object of the same type has health left" (06 §7.1); walks the object list
static int other_alive_of_type(int32_t mo) {
    for (int32_t th = G(THCAP, TH_NEXT); th != THCAP; th = G(th, TH_NEXT)) {
        if (G(th, TH_KIND) != TK_MOBJ) continue;
        if (th != mo && G(th, MO_TYPE) == G(mo, MO_TYPE) && G(th, MO_HEALTH) > 0) return 1;
    }
    return 0;
}

// ======================= §1 Hearing a shot =======================
// Opening of a line computed locally: noise spreading does not set the "last opening" (05 §0.2).
static void P_RecursiveSound(int32_t sec, int soundblocks) {
    // 06 §1: already reached by this shot with an equal or smaller value -> don't spread again
    if (G(sec, SEC_VALID) == validcount && G(sec, SEC_SNDTRAV) <= soundblocks + 1) return;
    S(sec, SEC_VALID, validcount);
    S(sec, SEC_SNDTRAV, soundblocks + 1);              // noise value 1 or 2
    S(sec, SEC_SNDTARGET, soundtarget);
    int32_t n = G(sec, SEC_LINECOUNT), lst = G(sec, SEC_LINES);
    for (int32_t i = 0; i < n; i++) {                  // lines in stored order, depth first
        int32_t ln = G(lst, i);
        if (!(G(ln, LN_FLAGS) & 4)) continue;          // only lines flagged two-sided
        int32_t front = G(ln, LN_FRONTSEC), back = G(ln, LN_BACKSEC);
        if (!back) continue;                           // no back side: opening height 0
        fixed_t top = G(front, SEC_CEILH) < G(back, SEC_CEILH) ? G(front, SEC_CEILH) : G(back, SEC_CEILH);
        fixed_t bot = G(front, SEC_FLOORH) > G(back, SEC_FLOORH) ? G(front, SEC_FLOORH) : G(back, SEC_FLOORH);
        if (sub(top, bot) <= 0) continue;              // closed door stops it
        int32_t other = (front == sec) ? back : front;
        if (G(ln, LN_FLAGS) & 64) {                    // sound-blocking: passes only once
            if (!soundblocks) P_RecursiveSound(other, 1);
        } else
            P_RecursiveSound(other, soundblocks);
    }
}

void P_NoiseAlert(int32_t target, int32_t emitter) {   // 06 §1
    soundtarget = target;
    validcount++;
    P_RecursiveSound(mo_sector(emitter), 0);
}

// ======================= §3 Reach and willingness =======================
static int P_CheckMeleeRange(int32_t actor) {          // 06 §3.1
    int32_t pl = G(actor, MO_TARGET);
    if (!pl) return 0;
    fixed_t dist = P_AproxDistance(sub(G(pl, MO_X), G(actor, MO_X)), sub(G(pl, MO_Y), G(actor, MO_Y)));
    if (dist >= add(MELEERANGE - 20 * FRACUNIT, INFO(pl, MI_RADIUS))) return 0;   // type's radius
    if (!P_CheckSight(actor, pl)) return 0;
    return 1;
}

static int P_CheckMissileRange(int32_t actor) {        // 06 §3.2
    int32_t t = G(actor, MO_TARGET);
    if (!P_CheckSight(actor, t)) return 0;                                  // 1
    if (G(actor, MO_FLAGS) & MF_JUST_HURT) {                                // 2
        S(actor, MO_FLAGS, G(actor, MO_FLAGS) & ~MF_JUST_HURT);
        return 1;
    }
    if (G(actor, MO_REACTION)) return 0;                                    // 3
    int32_t dist = sub(P_AproxDistance(sub(G(t, MO_X), G(actor, MO_X)), sub(G(t, MO_Y), G(actor, MO_Y))),
                       64 * FRACUNIT);                                       // 4
    if (!INFO(actor, MI_MELEE_STATE)) dist = sub(dist, 128 * FRACUNIT);
    dist >>= 16;                                                            // round down to whole units
    int type = G(actor, MO_TYPE);                                           // 5
    if (type == MT_ARCH_VILE && dist > 14 * 64) return 0;
    if (type == MT_REVENANT) { if (dist < 196) return 0; dist >>= 1; }
    if (type == MT_CYBERDEMON || type == MT_SPIDER_MASTERMIND || type == MT_LOST_SOUL) dist >>= 1;
    if (dist > 200) dist = 200;                                             // 6
    if (type == MT_CYBERDEMON && dist > 160) dist = 160;
    if (P_Random() < dist) return 0;                                        // 7
    return 1;
}

// ======================= §4 Walking =======================
static int P_Move(int32_t actor) {                      // 06 §4.1
    int dir = G(actor, MO_MOVEDIR);
    if (dir == DI_NODIR) return 0;
    if ((unsigned)dir >= 8) I_Error("Weird actor->movedir!");
    int32_t speed = INFO(actor, MI_SPEED);
    fixed_t tryx = add(G(actor, MO_X), (int32_t)((uint32_t)speed * (uint32_t)xspeed[dir]));
    fixed_t tryy = add(G(actor, MO_Y), (int32_t)((uint32_t)speed * (uint32_t)yspeed[dir]));
    if (!P_TryMove(actor, tryx, tryy)) {
        // 1. floating monster that would fit at another height
        if ((G(actor, MO_FLAGS) & MF_FLOATS) && floatok) {
            if (G(actor, MO_Z) < tmfloorz) S(actor, MO_Z, add(G(actor, MO_Z), FLOATSPEED));
            else S(actor, MO_Z, sub(G(actor, MO_Z), FLOATSPEED));
            S(actor, MO_FLAGS, G(actor, MO_FLAGS) | MF_ADJUSTING_HEIGHT);
            return 1;
        }
        // 2. no touched special lines. A count of -1 (check within a check, 05 §0.2) counts as none:
        //    see NOTES.md (the original would read before the list).
        if (numspechit <= 0) return 0;
        // 3. use the touched lines from last to first, front side; count ends at -1
        S(actor, MO_MOVEDIR, DI_NODIR);
        int good = 0;
        for (;;) {
            int c = numspechit;
            numspechit = c - 1;
            if (c == 0) break;
            int32_t ld = G(SPECHIT_BASE, numspechit);
            if (P_UseSpecialLine(actor, ld, 0)) good = 1;
        }
        return good;
    }
    S(actor, MO_FLAGS, G(actor, MO_FLAGS) & ~MF_ADJUSTING_HEIGHT);
    if (!(G(actor, MO_FLAGS) & MF_FLOATS)) S(actor, MO_Z, G(actor, MO_FLOORZ));
    return 1;
}

static int P_TryWalk(int32_t actor) {                   // 06 §4.2
    if (!P_Move(actor)) return 0;
    S(actor, MO_MOVECOUNT, P_Random() & 15);
    return 1;
}

static void P_NewChaseDir(int32_t actor) {              // 06 §4.3
    int32_t t = G(actor, MO_TARGET);
    if (!t) I_Error("P_NewChaseDir: called with no target");
    int olddir = G(actor, MO_MOVEDIR);
    int turnaround = opposite[olddir];
    int32_t deltax = sub(G(t, MO_X), G(actor, MO_X));
    int32_t deltay = sub(G(t, MO_Y), G(actor, MO_Y));
    int d1, d2, tdir;
    if (deltax > 10 * FRACUNIT) d1 = DI_EAST;
    else if (deltax < -10 * FRACUNIT) d1 = DI_WEST;
    else d1 = DI_NODIR;
    if (deltay < -10 * FRACUNIT) d2 = DI_SOUTH;
    else if (deltay > 10 * FRACUNIT) d2 = DI_NORTH;
    else d2 = DI_NODIR;
    // 1. diagonal
    if (d1 != DI_NODIR && d2 != DI_NODIR) {
        S(actor, MO_MOVEDIR, diags[((deltay < 0) << 1) + (deltax > 0)]);
        if (G(actor, MO_MOVEDIR) != turnaround && P_TryWalk(actor)) return;
    }
    // 2. straight: the draw is always made
    if (P_Random() > 200 || iabs(deltay) > iabs(deltax)) { tdir = d1; d1 = d2; d2 = tdir; }
    if (d1 == turnaround) d1 = DI_NODIR;
    if (d2 == turnaround) d2 = DI_NODIR;
    if (d1 != DI_NODIR) { S(actor, MO_MOVEDIR, d1); if (P_TryWalk(actor)) return; }
    if (d2 != DI_NODIR) { S(actor, MO_MOVEDIR, d2); if (P_TryWalk(actor)) return; }
    // 3. old way
    if (olddir != DI_NODIR) { S(actor, MO_MOVEDIR, olddir); if (P_TryWalk(actor)) return; }
    // 4. any way
    if (P_Random() & 1) {
        for (tdir = DI_EAST; tdir <= DI_SOUTHEAST; tdir++)
            if (tdir != turnaround) { S(actor, MO_MOVEDIR, tdir); if (P_TryWalk(actor)) return; }
    } else {
        for (tdir = DI_SOUTHEAST; tdir >= DI_EAST; tdir--)
            if (tdir != turnaround) { S(actor, MO_MOVEDIR, tdir); if (P_TryWalk(actor)) return; }
    }
    // 5. back
    if (turnaround != DI_NODIR) { S(actor, MO_MOVEDIR, turnaround); if (P_TryWalk(actor)) return; }
    S(actor, MO_MOVEDIR, DI_NODIR);
}

// ======================= §2 Waking up =======================
int P_LookForPlayers(int32_t actor, int allaround) {   // 06 §2.1
    int c = 0;
    int stop = (G(actor, MO_LASTLOOK) - 1) & 3;
    for (;; S(actor, MO_LASTLOOK, (G(actor, MO_LASTLOOK) + 1) & 3)) {
        int32_t p = PLAYERP(G(actor, MO_LASTLOOK));
        if (!G(p, P_INGAME)) continue;                                    // 1
        if (c++ == 2 || G(actor, MO_LASTLOOK) == stop) return 0;          // 2
        if (G(p, P_HEALTH) <= 0) continue;                                // 3 (player's health)
        int32_t pmo = G(p, P_MO);
        if (!P_CheckSight(actor, pmo)) continue;
        if (!allaround) {                                                 // 4
            uint32_t an = R_PointToAngle2(G(actor, MO_X), G(actor, MO_Y), G(pmo, MO_X), G(pmo, MO_Y))
                          - F(actor, MO_ANGLE);
            if (an > ANG90 && an < ANG270) {
                fixed_t dist = P_AproxDistance(sub(G(pmo, MO_X), G(actor, MO_X)), sub(G(pmo, MO_Y), G(actor, MO_Y)));
                if (dist > MELEERANGE) continue;                          // behind
            }
        }
        S(actor, MO_TARGET, pmo);                                         // 5
        return 1;
    }
}

static void A_Look(int32_t actor) {                     // 06 §2
    S(actor, MO_THRESHOLD, 0);                          // loyalty 0
    int32_t targ = G(mo_sector(actor), SEC_SNDTARGET);
    int seen = 0;
    if (targ && (G(targ, MO_FLAGS) & MF_SHOOTABLE)) {   // 1
        S(actor, MO_TARGET, targ);
        if (G(actor, MO_FLAGS) & MF_AMBUSH) {
            if (P_CheckSight(actor, targ)) seen = 1;
        } else
            seen = 1;
    }
    if (!seen && !P_LookForPlayers(actor, 0)) return;  // 2, 3
    // seeyou: see-sound, then see-state
    int ss = INFO(actor, MI_SEE_SOUND);
    if (ss) {
        int sound;
        if (ss == SFX_POSIT1 || ss == SFX_POSIT2 || ss == SFX_POSIT3) sound = SFX_POSIT1 + P_Random() % 3;
        else if (ss == SFX_BGSIT1 || ss == SFX_BGSIT2) sound = SFX_BGSIT1 + P_Random() % 2;
        else sound = ss;
        int type = G(actor, MO_TYPE);
        if (type == MT_SPIDER_MASTERMIND || type == MT_CYBERDEMON) S_StartSound(0, sound);   // everywhere
        else S_StartSound(actor, sound);
    }
    P_SetMobjState(actor, INFO(actor, MI_SEE_STATE));
}

// ======================= §5 Chasing =======================
static void A_Chase(int32_t actor) {
    // 1. reaction
    if (G(actor, MO_REACTION)) S(actor, MO_REACTION, G(actor, MO_REACTION) - 1);
    // 2. loyalty
    if (G(actor, MO_THRESHOLD)) {
        int32_t t = G(actor, MO_TARGET);
        if (!t || G(t, MO_HEALTH) <= 0) S(actor, MO_THRESHOLD, 0);
        else S(actor, MO_THRESHOLD, G(actor, MO_THRESHOLD) - 1);
    }
    // 3. turning toward the walking direction
    if (G(actor, MO_MOVEDIR) < 8) {
        uint32_t ang = F(actor, MO_ANGLE) & (7u << 29);
        int32_t delta = (int32_t)(ang - ((uint32_t)G(actor, MO_MOVEDIR) << 29));
        if (delta > 0) ang -= ANG90 / 2;
        else if (delta < 0) ang += ANG90 / 2;
        S(actor, MO_ANGLE, ang);
    }
    // 4. lost target
    int32_t t = G(actor, MO_TARGET);
    if (!t || !(G(t, MO_FLAGS) & MF_SHOOTABLE)) {
        if (P_LookForPlayers(actor, 1)) return;
        P_SetMobjState(actor, INFO(actor, MI_FIRST_STATE));
        return;
    }
    // 5. pause after an attack
    if (G(actor, MO_FLAGS) & MF_JUST_ATTACKED) {
        S(actor, MO_FLAGS, G(actor, MO_FLAGS) & ~MF_JUST_ATTACKED);
        if (gameskill != 4 && !fastparm) P_NewChaseDir(actor);
        return;
    }
    // 6. melee
    if (INFO(actor, MI_MELEE_STATE) && P_CheckMeleeRange(actor)) {
        if (INFO(actor, MI_ATTACK_SOUND)) S_StartSound(actor, INFO(actor, MI_ATTACK_SOUND));
        P_SetMobjState(actor, INFO(actor, MI_MELEE_STATE));
        return;
    }
    // 7. shooting
    if (INFO(actor, MI_MISSILE_STATE)) {
        if (!(gameskill < 4 && !fastparm && G(actor, MO_MOVECOUNT))) {
            if (P_CheckMissileRange(actor)) {
                P_SetMobjState(actor, INFO(actor, MI_MISSILE_STATE));
                S(actor, MO_FLAGS, G(actor, MO_FLAGS) | MF_JUST_ATTACKED);
                return;
            }
        }
    }
    // 8. changing player (network game)
    if (netgame && !G(actor, MO_THRESHOLD) && !P_CheckSight(actor, G(actor, MO_TARGET))) {
        if (P_LookForPlayers(actor, 1)) return;
    }
    // 9. walking
    S(actor, MO_MOVECOUNT, G(actor, MO_MOVECOUNT) - 1);
    if (G(actor, MO_MOVECOUNT) < 0 || !P_Move(actor)) P_NewChaseDir(actor);
    // 10. noise
    if (INFO(actor, MI_ACTIVE_SOUND) && P_Random() < 3) S_StartSound(actor, INFO(actor, MI_ACTIVE_SOUND));
}

// ======================= §6 Attacks =======================
void A_FaceTarget(int32_t actor) {                      // 06 §6.1
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    S(actor, MO_FLAGS, G(actor, MO_FLAGS) & ~MF_AMBUSH);
    uint32_t a = R_PointToAngle2(G(actor, MO_X), G(actor, MO_Y), G(t, MO_X), G(t, MO_Y));
    if (G(t, MO_FLAGS) & MF_SHADOWED) a += P_Spread(21);
    S(actor, MO_ANGLE, a);
}

// 06 §6.2: one monster bullet: spread first, then damage, then fire
static void monster_bullet(int32_t actor, uint32_t bangle, fixed_t slope) {
    uint32_t angle = bangle + P_Spread(20);
    int damage = ((P_Random() % 5) + 1) * 3;
    P_LineAttack(actor, angle, MISSILERANGE, slope, damage);
}

static void A_PosAttack(int32_t actor) {                // zombieman: face, aim, sound
    if (!G(actor, MO_TARGET)) return;
    A_FaceTarget(actor);
    uint32_t angle = F(actor, MO_ANGLE);
    fixed_t slope = P_AimLineAttack(actor, angle, MISSILERANGE);
    S_StartSound(actor, SFX_PISTOL);
    monster_bullet(actor, angle, slope);
}

static void A_SPosAttack(int32_t actor) {               // shotgun guy, mastermind: sound, face, aim, 3
    if (!G(actor, MO_TARGET)) return;
    S_StartSound(actor, SFX_SHOTGN);
    A_FaceTarget(actor);
    uint32_t bangle = F(actor, MO_ANGLE);
    fixed_t slope = P_AimLineAttack(actor, bangle, MISSILERANGE);
    for (int i = 0; i < 3; i++) monster_bullet(actor, bangle, slope);
}

static void A_CPosAttack(int32_t actor) {               // chaingunner, SS: sound, face, aim, 1
    if (!G(actor, MO_TARGET)) return;
    S_StartSound(actor, SFX_SHOTGN);
    A_FaceTarget(actor);
    uint32_t bangle = F(actor, MO_ANGLE);
    fixed_t slope = P_AimLineAttack(actor, bangle, MISSILERANGE);
    monster_bullet(actor, bangle, slope);
}

static void keep_firing(int32_t actor, int limit) {    // 06 §6.2 keeping on firing
    A_FaceTarget(actor);
    if (P_Random() < limit) return;                     // the draw happens even without a target
    int32_t t = G(actor, MO_TARGET);
    if (!t || G(t, MO_HEALTH) <= 0 || !P_CheckSight(actor, t))
        P_SetMobjState(actor, INFO(actor, MI_SEE_STATE));
}

static void A_TroopAttack(int32_t actor) {             // 06 §6.3 imp
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    A_FaceTarget(actor);
    if (P_CheckMeleeRange(actor)) {
        S_StartSound(actor, SFX_CLAW);
        int damage = (P_Random() % 8 + 1) * 3;
        P_DamageMobj(t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(actor, t, MT_IMP_SHOT);
}

static void A_SargAttack(int32_t actor) {              // 06 §6.3 demon, spectre (1.9: reach check)
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    A_FaceTarget(actor);
    if (P_CheckMeleeRange(actor)) {
        int damage = ((P_Random() % 10) + 1) * 4;
        P_DamageMobj(t, actor, actor, damage);
    }
}

static void A_HeadAttack(int32_t actor) {              // 06 §6.3 cacodemon
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    A_FaceTarget(actor);
    if (P_CheckMeleeRange(actor)) {
        int damage = (P_Random() % 6 + 1) * 10;
        P_DamageMobj(t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(actor, t, MT_CACODEMON_SHOT);
}

static void A_CyberAttack(int32_t actor) {             // 06 §6.3 cyberdemon
    if (!G(actor, MO_TARGET)) return;
    A_FaceTarget(actor);
    P_SpawnMissile(actor, G(actor, MO_TARGET), MT_ROCKET);
}

static void A_BruisAttack(int32_t actor) {             // 06 §6.3 baron, hell knight: no facing
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    if (P_CheckMeleeRange(actor)) {
        S_StartSound(actor, SFX_CLAW);
        int damage = (P_Random() % 8 + 1) * 10;
        P_DamageMobj(t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(actor, t, MT_BARON_SHOT);
}

static void A_BspiAttack(int32_t actor) {              // 06 §6.3 arachnotron
    if (!G(actor, MO_TARGET)) return;
    A_FaceTarget(actor);
    P_SpawnMissile(actor, G(actor, MO_TARGET), MT_ARACHNOTRON_SHOT);
}

static void A_SkelWhoosh(int32_t actor) {              // 06 §6.3 before the revenant's punch
    if (!G(actor, MO_TARGET)) return;
    A_FaceTarget(actor);
    S_StartSound(actor, SFX_SKESWG);
}

static void A_SkelFist(int32_t actor) {                // 06 §6.3 revenant punch: sound after the roll
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    A_FaceTarget(actor);
    if (P_CheckMeleeRange(actor)) {
        int damage = ((P_Random() % 10) + 1) * 6;
        S_StartSound(actor, SFX_SKEPCH);
        P_DamageMobj(t, actor, actor, damage);
    }
}

// ---------------- §6.4 revenant homing missile ----------------
static void A_SkelMissile(int32_t actor) {
    if (!G(actor, MO_TARGET)) return;
    A_FaceTarget(actor);
    S(actor, MO_Z, add(G(actor, MO_Z), 16 * FRACUNIT));          // as if 16 units higher
    int32_t mo = P_SpawnMissile(actor, G(actor, MO_TARGET), MT_REVENANT_MISSILE);
    S(actor, MO_Z, sub(G(actor, MO_Z), 16 * FRACUNIT));
    S(mo, MO_X, add(G(mo, MO_X), G(mo, MO_MOMX)));               // shift without relinking
    S(mo, MO_Y, add(G(mo, MO_Y), G(mo, MO_MOMY)));
    S(mo, MO_TRACER, G(actor, MO_TARGET));
}

static void A_Tracer(int32_t actor) {
    if (gametic & 3) return;                                     // game clock, not level clock
    P_SpawnPuff(G(actor, MO_X), G(actor, MO_Y), G(actor, MO_Z));  // 1
    int32_t th = P_SpawnMobj(sub(G(actor, MO_X), G(actor, MO_MOMX)), sub(G(actor, MO_Y), G(actor, MO_MOMY)),
                             G(actor, MO_Z), MT_SMOKE);          // 2
    S(th, MO_MOMZ, FRACUNIT);
    S(th, MO_TICS, G(th, MO_TICS) - (P_Random() & 3));
    if (G(th, MO_TICS) < 1) S(th, MO_TICS, 1);
    int32_t dest = G(actor, MO_TRACER);                          // 3
    if (!dest || G(dest, MO_HEALTH) <= 0) return;
    uint32_t exact = R_PointToAngle2(G(actor, MO_X), G(actor, MO_Y), G(dest, MO_X), G(dest, MO_Y));   // 4
    uint32_t ang = F(actor, MO_ANGLE);
    if (exact != ang) {
        if (exact - ang > 0x80000000u) {
            ang -= TRACEANGLE;
            if (exact - ang < 0x80000000u) ang = exact;
        } else {
            ang += TRACEANGLE;
            if (exact - ang > 0x80000000u) ang = exact;
        }
    }
    S(actor, MO_ANGLE, ang);
    mom_from_angle(actor);                                       // 5
    int32_t speed = INFO(actor, MI_SPEED);                       // 6
    int32_t dist = P_AproxDistance(sub(G(dest, MO_X), G(actor, MO_X)), sub(G(dest, MO_Y), G(actor, MO_Y)));
    dist = dist / speed;
    if (dist < 1) dist = 1;
    int32_t slope = sub(add(G(dest, MO_Z), 40 * FRACUNIT), G(actor, MO_Z)) / dist;
    if (slope < G(actor, MO_MOMZ)) S(actor, MO_MOMZ, sub(G(actor, MO_MOMZ), FRACUNIT / 8));
    else S(actor, MO_MOMZ, add(G(actor, MO_MOMZ), FRACUNIT / 8));
}

// ---------------- §6.5 mancubus ----------------
static void A_FatRaise(int32_t actor) {
    A_FaceTarget(actor);
    S_StartSound(actor, SFX_MANATK);
}
static void turn_shot(int32_t mo, uint32_t delta) {   // turned shot: new angle and x/y momentum
    S(mo, MO_ANGLE, F(mo, MO_ANGLE) + delta);
    mom_from_angle(mo);
}
static void A_FatAttack1(int32_t actor) {
    A_FaceTarget(actor);
    S(actor, MO_ANGLE, F(actor, MO_ANGLE) + FATSPREAD);
    P_SpawnMissile(actor, G(actor, MO_TARGET), MT_MANCUBUS_SHOT);
    int32_t mo = P_SpawnMissile(actor, G(actor, MO_TARGET), MT_MANCUBUS_SHOT);
    turn_shot(mo, FATSPREAD);
}
static void A_FatAttack2(int32_t actor) {
    A_FaceTarget(actor);
    S(actor, MO_ANGLE, F(actor, MO_ANGLE) - FATSPREAD);
    P_SpawnMissile(actor, G(actor, MO_TARGET), MT_MANCUBUS_SHOT);
    int32_t mo = P_SpawnMissile(actor, G(actor, MO_TARGET), MT_MANCUBUS_SHOT);
    turn_shot(mo, 0u - FATSPREAD * 2);
}
static void A_FatAttack3(int32_t actor) {
    A_FaceTarget(actor);
    int32_t mo = P_SpawnMissile(actor, G(actor, MO_TARGET), MT_MANCUBUS_SHOT);
    turn_shot(mo, 0u - FATSPREAD / 2);
    mo = P_SpawnMissile(actor, G(actor, MO_TARGET), MT_MANCUBUS_SHOT);
    turn_shot(mo, FATSPREAD / 2);
}

// ---------------- §6.6 arch-vile ----------------
// One object of a cell for the corpse search; returns 0 when the corpse fits (search stops).
static int PIT_VileCheck(int32_t thing) {
    if (!(G(thing, MO_FLAGS) & MF_CORPSE)) return 1;
    if (G(thing, MO_TICS) != -1) return 1;                       // endless state
    if (INFO(thing, MI_RAISE_STATE) == S_NULL) return 1;
    int32_t maxdist = add(INFO(thing, MI_RADIUS), mobjinfo[MT_ARCH_VILE][MI_RADIUS]);
    if (iabs(sub(G(thing, MO_X), viletryx)) > maxdist || iabs(sub(G(thing, MO_Y), viletryy)) > maxdist) return 1;
    corpsehit = thing;
    S(thing, MO_MOMX, 0);
    S(thing, MO_MOMY, 0);
    S(thing, MO_HEIGHT, (uint32_t)G(thing, MO_HEIGHT) << 2);
    int check = P_CheckPosition(thing, G(thing, MO_X), G(thing, MO_Y));
    S(thing, MO_HEIGHT, G(thing, MO_HEIGHT) >> 2);
    return check ? 0 : 1;                        // a corpse that fits stops the search (06 §6, "the first corpse that fits")
}

static void A_VileChase(int32_t actor) {
    int dir = G(actor, MO_MOVEDIR);
    if (dir != DI_NODIR) {
        int32_t speed = INFO(actor, MI_SPEED);
        viletryx = add(G(actor, MO_X), (int32_t)((uint32_t)speed * (uint32_t)xspeed[dir]));
        viletryy = add(G(actor, MO_Y), (int32_t)((uint32_t)speed * (uint32_t)yspeed[dir]));
        int32_t xl = sub(sub(viletryx, bmaporgx), MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        int32_t xh = add(sub(viletryx, bmaporgx), MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        int32_t yl = sub(sub(viletryy, bmaporgy), MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        int32_t yh = add(sub(viletryy, bmaporgy), MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        for (int32_t bx = xl; bx <= xh; bx++)
            for (int32_t by = yl; by <= yh; by++) {
                if (P_BlockThingsIterator(bx, by, PIT_VileCheck)) continue;   // 05 §2 cell order
                // the first corpse that fits
                int32_t temp = G(actor, MO_TARGET);              // 1. face the corpse, keep target
                S(actor, MO_TARGET, corpsehit);
                A_FaceTarget(actor);
                S(actor, MO_TARGET, temp);
                P_SetMobjState(actor, S_VILE_HEAL1);             // 2
                S_StartSound(corpsehit, SFX_SLOP);
                int type = G(corpsehit, MO_TYPE);
                P_SetMobjState(corpsehit, mobjinfo[type][MI_RAISE_STATE]);
                S(corpsehit, MO_HEIGHT, (uint32_t)G(corpsehit, MO_HEIGHT) << 2);   // 3
                S(corpsehit, MO_FLAGS, mobjinfo[type][MI_FLAGS]);
                S(corpsehit, MO_HEALTH, mobjinfo[type][MI_HEALTH]);
                S(corpsehit, MO_TARGET, 0);
                return;                                          // 4. no chase
            }
    }
    A_Chase(actor);
}

static void A_VileStart(int32_t actor) { S_StartSound(actor, SFX_VILATK); }

static void A_Fire(int32_t actor) {                     // keeping the fire on the victim
    int32_t dest = G(actor, MO_TRACER);
    if (!dest) return;
    if (!P_CheckSight(G(actor, MO_TARGET), dest)) return;      // the arch-vile must see the victim
    uint32_t an = F(dest, MO_ANGLE) >> ANGLETOFINESHIFT;       // direction the victim faces
    P_UnsetThingPosition(actor);
    S(actor, MO_X, add(G(dest, MO_X), FixedMul(24 * FRACUNIT, finecosine(an))));
    S(actor, MO_Y, add(G(dest, MO_Y), FixedMul(24 * FRACUNIT, finesine(an))));
    S(actor, MO_Z, G(dest, MO_Z));
    P_SetThingPosition(actor);
}
static void A_StartFire(int32_t actor) { S_StartSound(actor, SFX_FLAMST); A_Fire(actor); }
static void A_FireCrackle(int32_t actor) { S_StartSound(actor, SFX_FLAME); A_Fire(actor); }

static void A_VileTarget(int32_t actor) {              // marking the victim
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    A_FaceTarget(actor);
    int32_t fog = P_SpawnMobj(G(t, MO_X), G(t, MO_X), G(t, MO_Z), MT_ARCH_VILE_FIRE);   // (x, x): kept mistake
    S(actor, MO_TRACER, fog);
    S(fog, MO_TARGET, actor);
    S(fog, MO_TRACER, t);
    A_Fire(fog);
}

static void A_VileAttack(int32_t actor) {              // the blast
    int32_t t = G(actor, MO_TARGET);
    if (!t) return;
    A_FaceTarget(actor);
    if (!P_CheckSight(actor, t)) return;
    S_StartSound(actor, SFX_BAREXP);
    P_DamageMobj(t, actor, actor, 20);
    S(t, MO_MOMZ, 1000 * FRACUNIT / INFO(t, MI_MASS));
    uint32_t an = F(actor, MO_ANGLE) >> ANGLETOFINESHIFT;     // the arch-vile's angle
    int32_t fire = G(actor, MO_TRACER);
    if (!fire) return;
    S(fire, MO_X, sub(G(t, MO_X), FixedMul(24 * FRACUNIT, finecosine(an))));
    S(fire, MO_Y, sub(G(t, MO_Y), FixedMul(24 * FRACUNIT, finesine(an))));
    P_RadiusAttack(fire, actor, 70);
}

// ---------------- §6.7 lost soul ----------------
static void A_SkullAttack(int32_t actor) {
    int32_t dest = G(actor, MO_TARGET);
    if (!dest) return;
    S(actor, MO_FLAGS, G(actor, MO_FLAGS) | MF_CHARGING);
    S_StartSound(actor, INFO(actor, MI_ATTACK_SOUND));
    A_FaceTarget(actor);
    uint32_t an = F(actor, MO_ANGLE) >> ANGLETOFINESHIFT;
    S(actor, MO_MOMX, FixedMul(SKULLSPEED, finecosine(an)));
    S(actor, MO_MOMY, FixedMul(SKULLSPEED, finesine(an)));
    int32_t dist = P_AproxDistance(sub(G(dest, MO_X), G(actor, MO_X)), sub(G(dest, MO_Y), G(actor, MO_Y)));
    dist = dist / SKULLSPEED;
    if (dist < 1) dist = 1;
    S(actor, MO_MOMZ, sub(add(G(dest, MO_Z), G(dest, MO_HEIGHT) >> 1), G(actor, MO_Z)) / dist);
}

// ---------------- §6.8 pain elemental ----------------
static void A_PainShootSkull(int32_t actor, uint32_t angle) {
    int count = 0;                                               // 1. count lost souls (dying included)
    for (int32_t th = G(THCAP, TH_NEXT); th != THCAP; th = G(th, TH_NEXT))
        if (G(th, TH_KIND) == TK_MOBJ && G(th, MO_TYPE) == MT_LOST_SOUL) count++;
    if (count > 20) return;
    uint32_t an = angle >> ANGLETOFINESHIFT;                     // 2
    int32_t prestep = 4 * FRACUNIT + 3 * (INFO(actor, MI_RADIUS) + mobjinfo[MT_LOST_SOUL][MI_RADIUS]) / 2;
    fixed_t x = add(G(actor, MO_X), FixedMul(prestep, finecosine(an)));
    fixed_t y = add(G(actor, MO_Y), FixedMul(prestep, finesine(an)));
    fixed_t z = add(G(actor, MO_Z), 8 * FRACUNIT);
    int32_t newmobj = P_SpawnMobj(x, y, z, MT_LOST_SOUL);
    if (!P_TryMove(newmobj, G(newmobj, MO_X), G(newmobj, MO_Y))) {   // 3
        P_DamageMobj(newmobj, actor, actor, 10000);
        return;
    }
    S(newmobj, MO_TARGET, G(actor, MO_TARGET));                  // 4
    A_SkullAttack(newmobj);
}
static void A_PainAttack(int32_t actor) {
    if (!G(actor, MO_TARGET)) return;
    A_FaceTarget(actor);
    A_PainShootSkull(actor, F(actor, MO_ANGLE));
}
static void A_Fall(int32_t actor) { S(actor, MO_FLAGS, G(actor, MO_FLAGS) & ~MF_SOLID); }   // §7 passable
static void A_PainDie(int32_t actor) {
    A_Fall(actor);
    A_PainShootSkull(actor, F(actor, MO_ANGLE) + ANG90);
    A_PainShootSkull(actor, F(actor, MO_ANGLE) + ANG180);
    A_PainShootSkull(actor, F(actor, MO_ANGLE) + ANG270);
}

// ======================= §7 Pain and death =======================
static void A_Pain(int32_t actor) {
    if (INFO(actor, MI_PAIN_SOUND)) S_StartSound(actor, INFO(actor, MI_PAIN_SOUND));
}
static void A_Scream(int32_t actor) {                  // death cry
    int ds = INFO(actor, MI_DEATH_SOUND), sound;
    if (!ds) return;
    if (ds == SFX_PODTH1 || ds == SFX_PODTH2 || ds == SFX_PODTH3) sound = SFX_PODTH1 + P_Random() % 3;
    else if (ds == SFX_BGDTH1 || ds == SFX_BGDTH2) sound = SFX_BGDTH1 + P_Random() % 2;
    else sound = ds;
    int type = G(actor, MO_TYPE);
    if (type == MT_SPIDER_MASTERMIND || type == MT_CYBERDEMON) S_StartSound(0, sound);
    else S_StartSound(actor, sound);
}
static void A_XScream(int32_t actor) { S_StartSound(actor, SFX_SLOP); }
static void A_PlayerScream(int32_t mo) {
    int sound = SFX_PLDETH;
    if (is_doom2 && G(mo, MO_HEALTH) < -50) sound = SFX_PDIEHI;
    S_StartSound(mo, sound);
}
static void A_Explode(int32_t mo) { P_RadiusAttack(mo, G(mo, MO_TARGET), 128); }

// ---------------- §7.1 last boss ----------------
static void A_BossDeath(int32_t mo) {
    int type = G(mo, MO_TYPE);
    // which boss counts
    if (is_doom2) {
        if (gamemap != 7) return;
        if (type != MT_MANCUBUS && type != MT_ARACHNOTRON) return;
    } else if (is_ultimate) {                                    // 06 §7.1 table
        switch (gameepisode) {
        case 1: if (gamemap != 8 || type != MT_BARON) return; break;
        case 2: if (gamemap != 8 || type != MT_CYBERDEMON) return; break;
        case 3: if (gamemap != 8 || type != MT_SPIDER_MASTERMIND) return; break;
        case 4:
            if (gamemap == 6) { if (type != MT_CYBERDEMON) return; }
            else if (gamemap == 8) { if (type != MT_SPIDER_MASTERMIND) return; }
            else return;
            break;
        default: if (gamemap != 8) return; break;
        }
    } else {                                                     // 16 §16.5.2 before Ultimate
        if (gamemap != 8) return;
        if (type == MT_BARON && gameepisode != 1) return;
    }
    if (!player_count_alive_any()) return;                       // a player has health left
    if (other_alive_of_type(mo)) return;                         // no other of the type alive
    // victory
    if (is_doom2) {
        if (gamemap == 7) {
            if (type == MT_MANCUBUS) { EV_DoFloorTag(666, FLOOR_LOWER_TO_LOWEST); return; }
            if (type == MT_ARACHNOTRON) { EV_DoFloorTag(667, FLOOR_RAISE_TO_TEXTURE); return; }
        }
    } else {
        switch (gameepisode) {
        case 1: EV_DoFloorTag(666, FLOOR_LOWER_TO_LOWEST); return;
        case 4:
            if (gamemap == 6) { EV_DoDoorTag(666, DOOR_BLAZE_OPEN); return; }
            if (gamemap == 8) { EV_DoFloorTag(666, FLOOR_LOWER_TO_LOWEST); return; }
            break;
        }
    }
    G_ExitLevel();
}

static void A_KeenDie(int32_t mo) {
    A_Fall(mo);
    if (other_alive_of_type(mo)) return;
    EV_DoDoorTag(666, DOOR_OPEN);                                // open and stay, normal speed
}

// ======================= §8 Icon of Sin =======================
static void A_BrainAwake(int32_t mo) {
    (void)mo;
    numbrainspots = 0;
    brainspot_cur = 0;
    for (int32_t th = G(THCAP, TH_NEXT); th != THCAP; th = G(th, TH_NEXT)) {
        if (G(th, TH_KIND) != TK_MOBJ || G(th, MO_TYPE) != MT_CUBE_TARGET) continue;
        if (numbrainspots >= 32) continue;                       // room for 32 (see NOTES.md)
        WR(BRAINTARG_BASE + numbrainspots, th);
        numbrainspots++;
    }
    S_StartSound(0, SFX_BOSSIT);
}

static void A_BrainPain(int32_t mo) { (void)mo; S_StartSound(0, SFX_BOSPN); }

static void brain_explosion(fixed_t x, fixed_t y) {    // "one explosion", steps 1..5
    fixed_t z = 128 + P_Random() * 2 * FRACUNIT;                 // 1. 128 raw
    int32_t th = P_SpawnMobj(x, y, z, MT_ROCKET);                // 2
    S(th, MO_MOMZ, P_Random() * 512);                            // 3
    P_SetMobjState(th, S_BRAINEXPLODE1);                         // 4
    S(th, MO_TICS, G(th, MO_TICS) - (P_Random() & 7));           // 5
    if (G(th, MO_TICS) < 1) S(th, MO_TICS, 1);
}

static void A_BrainScream(int32_t mo) {                // death explosions
    fixed_t y = sub(G(mo, MO_Y), 320 * FRACUNIT);
    for (int32_t off = -196 * FRACUNIT; off < 320 * FRACUNIT; off += FRACUNIT * 8)
        brain_explosion(add(G(mo, MO_X), off), y);
    S_StartSound(0, SFX_BOSDTH);
}

static void A_BrainExplode(int32_t mo) {               // the next explosion
    int32_t d = (int32_t)P_Spread(0);                            // first - second, before the height
    fixed_t x = add(G(mo, MO_X), (int32_t)((uint32_t)d * 2048u));
    brain_explosion(x, G(mo, MO_Y));
}

static void A_BrainDie(int32_t mo) { (void)mo; G_ExitLevel(); }

static void A_BrainSpit(int32_t mo) {
    brain_switch ^= 1;                                           // 1
    if (gameskill <= 1 && !brain_switch) return;
    if (numbrainspots <= 0) return;                              // no spots: nothing (13 #24)
    int32_t targ = G(BRAINTARG_BASE, brainspot_cur);             // 2
    brainspot_cur = (brainspot_cur + 1) % numbrainspots;
    int32_t newmobj = P_SpawnMissile(mo, targ, MT_SPAWN_CUBE);   // 3
    S(newmobj, MO_TARGET, targ);
    int32_t momy = G(newmobj, MO_MOMY);                          // 4
    int32_t tics = states[G(newmobj, MO_STATE)][ST_TICS];
    if (momy == 0 || tics == 0) S(newmobj, MO_REACTION, 0);      // undefined by the spec
    else S(newmobj, MO_REACTION, (sub(G(targ, MO_Y), G(mo, MO_Y)) / momy) / tics);
    S_StartSound(0, SFX_BOSPIT);                                 // 5
}

static void A_SpawnFly(int32_t mo) {                   // flying cube
    S(mo, MO_REACTION, G(mo, MO_REACTION) - 1);
    if (G(mo, MO_REACTION)) return;
    int32_t targ = G(mo, MO_TARGET);
    int32_t fog = P_SpawnMobj(ox(targ), oy(targ), oz(targ), MT_SPAWN_FIRE);   // 1
    S_StartSound(fog, SFX_TELEPT);
    int r = P_Random(), type;                                    // 2
    if (r < 50) type = MT_IMP;
    else if (r < 90) type = MT_DEMON;
    else if (r < 120) type = MT_SPECTRE;
    else if (r < 130) type = MT_PAIN_ELEMENTAL;
    else if (r < 160) type = MT_CACODEMON;
    else if (r < 162) type = MT_ARCH_VILE;
    else if (r < 172) type = MT_REVENANT;
    else if (r < 192) type = MT_ARACHNOTRON;
    else if (r < 222) type = MT_MANCUBUS;
    else if (r < 246) type = MT_HELL_KNIGHT;
    else type = MT_BARON;
    int32_t newmobj = P_SpawnMobj(ox(targ), oy(targ), oz(targ), type);       // 3
    if (P_LookForPlayers(newmobj, 1)) P_SetMobjState(newmobj, INFO(newmobj, MI_SEE_STATE));
    P_TeleportMove(newmobj, G(newmobj, MO_X), G(newmobj, MO_Y));             // 4
    P_RemoveMobj(mo);                                                        // 5
}
static void A_SpawnSound(int32_t mo) { S_StartSound(mo, SFX_BOSCUB); A_SpawnFly(mo); }

// ======================= dispatcher (06 §12, 07 §10) =======================
void P_CallAction(int action, int32_t mo) {
    switch (action) {
    case ACT_LOOK_FOR_A_TARGET:            A_Look(mo); break;
    case ACT_CHASE:                        A_Chase(mo); break;
    case ACT_CHASE_WITH_HOOF_STEP:         S_StartSound(mo, SFX_HOOF); A_Chase(mo); break;
    case ACT_CHASE_WITH_METAL_STEP:        S_StartSound(mo, SFX_METAL); A_Chase(mo); break;
    case ACT_CHASE_WITH_ARACHNOTRON_STEP:  S_StartSound(mo, SFX_BSPWLK); A_Chase(mo); break;
    case ACT_FACE_TARGET:                  A_FaceTarget(mo); break;
    case ACT_ZOMBIEMAN_SHOT:               A_PosAttack(mo); break;
    case ACT_SHOTGUN_GUY_SHOT:             A_SPosAttack(mo); break;
    case ACT_CHAINGUNNER_SHOT:             A_CPosAttack(mo); break;
    case ACT_CHAINGUNNER_KEEPS_FIRING:     keep_firing(mo, 40); break;
    case ACT_MASTERMIND_KEEPS_FIRING:      keep_firing(mo, 10); break;
    case ACT_IMP_ATTACK:                   A_TroopAttack(mo); break;
    case ACT_DEMON_BITE:                   A_SargAttack(mo); break;
    case ACT_CACODEMON_ATTACK:             A_HeadAttack(mo); break;
    case ACT_BARON_ATTACK:                 A_BruisAttack(mo); break;
    case ACT_CYBERDEMON_ROCKET:            A_CyberAttack(mo); break;
    case ACT_ARACHNOTRON_SHOT:             A_BspiAttack(mo); break;
    case ACT_REVENANT_SWING:               A_SkelWhoosh(mo); break;
    case ACT_REVENANT_PUNCH:               A_SkelFist(mo); break;
    case ACT_REVENANT_LAUNCH:              A_SkelMissile(mo); break;
    case ACT_HOMING:                       A_Tracer(mo); break;
    case ACT_MANCUBUS_READY:               A_FatRaise(mo); break;
    case ACT_MANCUBUS_VOLLEY_1:            A_FatAttack1(mo); break;
    case ACT_MANCUBUS_VOLLEY_2:            A_FatAttack2(mo); break;
    case ACT_MANCUBUS_VOLLEY_3:            A_FatAttack3(mo); break;
    case ACT_ARCH_VILE_CHASE:              A_VileChase(mo); break;
    case ACT_ARCH_VILE_START:              A_VileStart(mo); break;
    case ACT_ARCH_VILE_MARK:               A_VileTarget(mo); break;
    case ACT_ARCH_VILE_BLAST:              A_VileAttack(mo); break;
    case ACT_FIRE_FOLLOWS:                 A_Fire(mo); break;
    case ACT_FIRE_FOLLOWS_WITH_CRACKLE:    A_FireCrackle(mo); break;
    case ACT_FIRE_STARTS:                  A_StartFire(mo); break;
    case ACT_LOST_SOUL_CHARGE:             A_SkullAttack(mo); break;
    case ACT_PAIN_ELEMENTAL_ATTACK:        A_PainAttack(mo); break;
    case ACT_PAIN_ELEMENTAL_DEATH:         A_PainDie(mo); break;
    case ACT_PAIN_SOUND:                   A_Pain(mo); break;
    case ACT_BECOME_PASSABLE:              A_Fall(mo); break;
    case ACT_DEATH_CRY:                    A_Scream(mo); break;
    case ACT_GIB_SOUND:                    A_XScream(mo); break;
    case ACT_PLAYER_DEATH_CRY:             A_PlayerScream(mo); break;
    case ACT_EXPLODE:                      A_Explode(mo); break;
    case ACT_LAST_BOSS:                    A_BossDeath(mo); break;
    case ACT_LAST_KEEN:                    A_KeenDie(mo); break;
    case ACT_ICON_WAKES:                   A_BrainAwake(mo); break;
    case ACT_ICON_PAIN:                    A_BrainPain(mo); break;
    case ACT_ICON_DEATH_EXPLOSIONS:        A_BrainScream(mo); break;
    case ACT_ICON_ENDS_LEVEL:              A_BrainDie(mo); break;
    case ACT_ICON_EXPLOSION_AGAIN:         A_BrainExplode(mo); break;
    case ACT_SPIT_CUBE:                    A_BrainSpit(mo); break;
    case ACT_CUBE_FLIES:                   A_SpawnFly(mo); break;
    case ACT_CUBE_FLIES_WITH_SOUND:        A_SpawnSound(mo); break;
    case ACT_BFG_RAYS:                     A_BFGSpray(mo); break;      // 07 §3.7 (p_pspr.c)
    default:
        // Weapon actions (07 §10) belong to weapon pictures; no unpatched object state names one,
        // and patches can't change actions (15 §3). Nothing happens.
        break;
    }
}
int numbrainspots, brainspot_cur;
