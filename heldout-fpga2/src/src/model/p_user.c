// p_user.c -- the player's tic (spec chapter 04 §9). GPLv2.
// C reference model (testbench only); hardware-shaped, see README.md.
//
// REGISTERS: none of its own. Uses onground (04 §9.4: one value for all players), leveltime,
// is_doom2. The player's command lives in the player record (P_CMD_*); changes made here
// (chainsaw pull, special command) hold for the rest of the tic.
#include "game.h"

#define VIEWHEIGHT (41 * FRACUNIT)
#define MAXBOB     (16 * FRACUNIT)
#define ANG5       (ANG90 / 18)                   // 0x038E38E3
#define INVERSECOLORMAP 32

#define is_shareware (gamemode_edition == EDITION_SHAREWARE)   // flow.h

static int32_t mo_sector(int32_t mo) { return G(G(mo, MO_SUBSEC), SS_SECTOR); }
static int32_t addw(int32_t a, int32_t b) { return (int32_t)((uint32_t)a + (uint32_t)b); }

// 04 §9.3: push along an angle
static void P_Thrust(int32_t mo, uint32_t angle, fixed_t move) {
    angle >>= ANGLETOFINESHIFT;
    S(mo, MO_MOMX, addw(G(mo, MO_MOMX), FixedMul(move, finecosine(angle))));
    S(mo, MO_MOMY, addw(G(mo, MO_MOMY), FixedMul(move, finesine(angle))));
}

// 04 §9.4 eye height and bob
static void P_CalcHeight(int32_t player) {
    int32_t mo = G(player, P_MO);
    // bob: (momx^2 + momy^2) / 4, at most 16 units; calculated every tic
    int32_t bob = (int32_t)((uint32_t)FixedMul(G(mo, MO_MOMX), G(mo, MO_MOMX)) +
                            (uint32_t)FixedMul(G(mo, MO_MOMY), G(mo, MO_MOMY)));
    bob >>= 2;
    if (bob > MAXBOB) bob = MAXBOB;
    S(player, P_BOB, bob);
    if ((G(player, P_CHEATS) & CF_NOMOMENTUM) || !onground) {
        // in the air: not limited to the ceiling (kept mistake)
        S(player, P_VIEWZ, addw(G(mo, MO_Z), G(player, P_VIEWHEIGHT)));
        return;
    }
    uint32_t angle = (409u * (uint32_t)leveltime) & FINEMASK;
    fixed_t b = FixedMul(G(player, P_BOB) / 2, finesine(angle));
    if (G(player, P_STATE) == PST_LIVE) {                        // only if alive
        S(player, P_VIEWHEIGHT, addw(G(player, P_VIEWHEIGHT), G(player, P_DELTAVH)));   // 1
        if (G(player, P_VIEWHEIGHT) > VIEWHEIGHT) {              // 2
            S(player, P_VIEWHEIGHT, VIEWHEIGHT);
            S(player, P_DELTAVH, 0);
        }
        if (G(player, P_VIEWHEIGHT) < VIEWHEIGHT / 2) {          // 3
            S(player, P_VIEWHEIGHT, VIEWHEIGHT / 2);
            if (G(player, P_DELTAVH) <= 0) S(player, P_DELTAVH, 1);
        }
        if (G(player, P_DELTAVH)) {                              // 4
            S(player, P_DELTAVH, addw(G(player, P_DELTAVH), FRACUNIT / 4));
            if (!G(player, P_DELTAVH)) S(player, P_DELTAVH, 1);
        }
    }
    int32_t viewz = addw(addw(G(mo, MO_Z), G(player, P_VIEWHEIGHT)), b);
    if (viewz > G(mo, MO_CEILZ) - 4 * FRACUNIT) viewz = G(mo, MO_CEILZ) - 4 * FRACUNIT;
    S(player, P_VIEWZ, viewz);
}

// 04 §9.3 walking
static void P_MovePlayer(int32_t player) {
    int32_t mo = G(player, P_MO);
    int fwd = G(player, P_CMD_FWD), side = G(player, P_CMD_SIDE);
    S(mo, MO_ANGLE, F(mo, MO_ANGLE) + ((uint32_t)G(player, P_CMD_TURN) << 16));   // 1
    onground = G(mo, MO_Z) <= G(mo, MO_FLOORZ);                                    // 2
    if (fwd && onground) P_Thrust(mo, F(mo, MO_ANGLE), fwd * 2048);                // 3
    if (side && onground) P_Thrust(mo, F(mo, MO_ANGLE) - ANG90, side * 2048);      // 4
    if ((fwd || side) && G(mo, MO_STATE) == S_PLAY) P_SetMobjState(mo, S_PLAY_RUN1);   // 5
}

// 04 §9.6 dead
static void P_DeathThink(int32_t player) {
    int32_t mo = G(player, P_MO);
    P_MovePsprites(player);                                      // 1
    if (G(player, P_VIEWHEIGHT) > 6 * FRACUNIT) S(player, P_VIEWHEIGHT, G(player, P_VIEWHEIGHT) - FRACUNIT);   // 2
    if (G(player, P_VIEWHEIGHT) < 6 * FRACUNIT) S(player, P_VIEWHEIGHT, 6 * FRACUNIT);
    S(player, P_DELTAVH, 0);
    onground = G(mo, MO_Z) <= G(mo, MO_FLOORZ);                  // 3
    P_CalcHeight(player);                                        // 4
    int32_t att = G(player, P_ATTACKER);
    if (att && att != mo) {                                      // 5. looking at the killer
        uint32_t angle = R_PointToAngle2(G(mo, MO_X), G(mo, MO_Y), G(att, MO_X), G(att, MO_Y));
        uint32_t delta = angle - F(mo, MO_ANGLE);
        if (delta < ANG5 || delta > 0u - ANG5) {
            S(mo, MO_ANGLE, angle);
            if (G(player, P_DAMAGECOUNT)) S(player, P_DAMAGECOUNT, G(player, P_DAMAGECOUNT) - 1);
        } else if (delta < ANG180)
            S(mo, MO_ANGLE, F(mo, MO_ANGLE) + ANG5);
        else
            S(mo, MO_ANGLE, F(mo, MO_ANGLE) - ANG5);
    } else if (G(player, P_DAMAGECOUNT))                         // 6
        S(player, P_DAMAGECOUNT, G(player, P_DAMAGECOUNT) - 1);
    if (G(player, P_CMD_BUTTONS) & BT_USE) S(player, P_STATE, PST_REBORN);   // 7 (also special commands)
}

// 04 §9.5 choosing a weapon
static void choose_weapon(int32_t player) {
    int buttons = G(player, P_CMD_BUTTONS);
    if (!(buttons & BT_CHANGE)) return;
    int nw = (buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT;
    int rw = G(player, P_READYWEAPON);
    int32_t own = player + P_WEAPONOWNED;
    if (nw == WP_FIST && G(own, WP_CHAINSAW) && !(rw == WP_CHAINSAW && G(player, P_POWERS + PW_STRENGTH)))
        nw = WP_CHAINSAW;                                        // 1
    if (is_doom2 && nw == WP_SHOTGUN && G(own, WP_SUPERSHOTGUN) && rw != WP_SUPERSHOTGUN)
        nw = WP_SUPERSHOTGUN;                                    // 2
    if (G(own, nw) && nw != rw) {                                // 3
        if ((nw != WP_PLASMA && nw != WP_BFG) || !is_shareware) S(player, P_PENDINGWEAPON, nw);
    }
}

// 04 §9.2 a player's tic
void P_PlayerThink(int32_t player) {
    int32_t mo = G(player, P_MO);
    // 1. no clipping follows the cheat
    if (G(player, P_CHEATS) & CF_NOCLIP) S(mo, MO_FLAGS, G(mo, MO_FLAGS) | MF_NO_CLIPPING);
    else S(mo, MO_FLAGS, G(mo, MO_FLAGS) & ~MF_NO_CLIPPING);
    // 2. chainsaw pull: turn 0, forward 100, sideways 0
    if (G(mo, MO_FLAGS) & MF_JUST_ATTACKED) {
        S(player, P_CMD_TURN, 0);
        S(player, P_CMD_FWD, 0xc800 / 512);
        S(player, P_CMD_SIDE, 0);
        S(mo, MO_FLAGS, G(mo, MO_FLAGS) & ~MF_JUST_ATTACKED);
    }
    // 3. dead
    if (G(player, P_STATE) == PST_DEAD) { P_DeathThink(player); return; }
    // 4. held still after a teleport, or move
    if (G(mo, MO_REACTION)) S(mo, MO_REACTION, G(mo, MO_REACTION) - 1);
    else P_MovePlayer(player);
    // 5. eye height
    P_CalcHeight(player);
    // 6. sector specials (the body may have moved, so read its sector now)
    if (G(mo_sector(G(player, P_MO)), SEC_SPECIAL)) P_PlayerInSpecialSector(player);
    // 7. special command: all buttons released
    if (G(player, P_CMD_BUTTONS) & BT_SPECIAL) S(player, P_CMD_BUTTONS, 0);
    // 8. weapon choice
    choose_weapon(player);
    // 9. use
    if (G(player, P_CMD_BUTTONS) & BT_USE) {
        if (!G(player, P_USEDOWN)) { P_UseLines(player); S(player, P_USEDOWN, 1); }
    } else
        S(player, P_USEDOWN, 0);
    // 10. weapon pictures
    P_MovePsprites(player);
    // 11. powers and flashes (§9.7)
    mo = G(player, P_MO);
    int32_t pw = player + P_POWERS;
    if (G(pw, PW_STRENGTH)) S(pw, PW_STRENGTH, G(pw, PW_STRENGTH) + 1);          // counts up
    if (G(pw, PW_INVULNERABILITY)) S(pw, PW_INVULNERABILITY, G(pw, PW_INVULNERABILITY) - 1);
    if (G(pw, PW_INVISIBILITY)) {
        S(pw, PW_INVISIBILITY, G(pw, PW_INVISIBILITY) - 1);
        if (!G(pw, PW_INVISIBILITY)) S(mo, MO_FLAGS, G(mo, MO_FLAGS) & ~MF_SHADOWED);
    }
    if (G(pw, PW_INFRARED)) S(pw, PW_INFRARED, G(pw, PW_INFRARED) - 1);
    if (G(pw, PW_IRONFEET)) S(pw, PW_IRONFEET, G(pw, PW_IRONFEET) - 1);
    if (G(player, P_DAMAGECOUNT)) S(player, P_DAMAGECOUNT, G(player, P_DAMAGECOUNT) - 1);
    if (G(player, P_BONUSCOUNT)) S(player, P_BONUSCOUNT, G(player, P_BONUSCOUNT) - 1);
    // fixed light table: "showing" = more than 128 tics left or (tics mod 16) >= 8
    int inv = G(pw, PW_INVULNERABILITY), ir = G(pw, PW_INFRARED);
    if (inv) S(player, P_FIXEDCMAP, (inv > 4 * 32 || (inv & 8)) ? INVERSECOLORMAP : 0);
    else if (ir) S(player, P_FIXEDCMAP, (ir > 4 * 32 || (ir & 8)) ? 1 : 0);
    else S(player, P_FIXEDCMAP, 0);
}
