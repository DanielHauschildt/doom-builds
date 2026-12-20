// p_pspr.c -- the weapon and flash pictures, weapon handling and attacks (spec chapter 07 §1-§3). GPLv2.
// C reference model (testbench only); hardware-shaped, see README.md.
//
// REGISTERS: none of its own. Player record fields P_PSP0_*/P_PSP1_* (state, tics, sx, sy).
// Uses: leveltime, linetarget, is_doom2, gamemode_edition (flow.h), bulletslope (world.h: the
// player's last gun aim; the crossing overflow of 05 §14.2 can overwrite it during a shot, so every
// bullet reads the register, not a copy).
#include "game.h"

#define WEAPONTOP    (32 * FRACUNIT)
#define WEAPONBOTTOM (128 * FRACUNIT)
#define RAISESPEED   (6 * FRACUNIT)
#define LOWERSPEED   (6 * FRACUNIT)
#define MELEERANGE   (64 * FRACUNIT)
#define MISSILERANGE (2048 * FRACUNIT)
#define BFGCELLS     40

#define is_shareware (gamemode_edition == EDITION_SHAREWARE)

#define PL_MO(p)  G(p, P_MO)
#define READY(p)  G(p, P_READYWEAPON)
#define AMMO_OF(w) weaponinfo[w][WI_AMMO]

static int32_t ammo_get(int32_t p, int am) { return G(p, P_AMMO + am); }
static void ammo_sub(int32_t p, int am, int n) { S(p, P_AMMO + am, G(p, P_AMMO + am) - n); }
static int psp_state(int32_t p, int pos) { return G(p, PSP_FIELD(pos, 0)); }

// ======================= §1 the two pictures =======================
void P_SetPsprite(int32_t player, int position, int stnum) {    // 07 §1.1
    do {
        if (!stnum) {                                            // 1. empty; tics and position stay
            S(player, PSP_FIELD(position, 0), 0);
            break;
        }
        S(player, PSP_FIELD(position, 0), stnum);                // 2
        S(player, PSP_FIELD(position, 1), states[stnum][ST_TICS]);
        if (states[stnum][ST_MISC1]) {                           // 3. patched offsets
            S(player, PSP_FIELD(position, 2), (uint32_t)states[stnum][ST_MISC1] << FRACBITS);
            S(player, PSP_FIELD(position, 3), (uint32_t)states[stnum][ST_MISC2] << FRACBITS);
        }
        if (states[stnum][ST_ACTION]) {                          // 4
            P_CallPspAction(states[stnum][ST_ACTION], player, position);
            if (!psp_state(player, position)) break;
        }
        stnum = states[psp_state(player, position)][ST_NEXT];    // 5. next of the state it has now
    } while (!G(player, PSP_FIELD(position, 1)));
}

void P_MovePsprites(int32_t player) {                            // 07 §1.2
    for (int i = 0; i < 2; i++) {
        int st = psp_state(player, i);
        if (st && G(player, PSP_FIELD(i, 1)) != -1) {
            S(player, PSP_FIELD(i, 1), G(player, PSP_FIELD(i, 1)) - 1);
            if (!G(player, PSP_FIELD(i, 1)))
                P_SetPsprite(player, i, states[psp_state(player, i)][ST_NEXT]);
        }
    }
    S(player, PSP_FIELD(PS_FLASH, 2), G(player, PSP_FIELD(PS_WEAPON, 2)));
    S(player, PSP_FIELD(PS_FLASH, 3), G(player, PSP_FIELD(PS_WEAPON, 3)));
}

void P_SetupPsprites(int32_t player) {                           // 07 §1.3
    for (int i = 0; i < 2; i++) S(player, PSP_FIELD(i, 0), 0);
    S(player, P_PENDINGWEAPON, READY(player));
    P_BringUpWeapon(player);
}

// ======================= §2 handling a weapon =======================
void P_BringUpWeapon(int32_t player) {                           // 07 §2.1
    if (G(player, P_PENDINGWEAPON) == WP_NOCHANGE) S(player, P_PENDINGWEAPON, READY(player));   // 1
    if (G(player, P_PENDINGWEAPON) == WP_CHAINSAW) S_StartSound(PL_MO(player), SFX_SAWUP);     // 2
    int newstate = weaponinfo[G(player, P_PENDINGWEAPON)][WI_UP];
    S(player, P_PENDINGWEAPON, WP_NOCHANGE);                     // 3
    S(player, PSP_FIELD(PS_WEAPON, 3), WEAPONBOTTOM);
    P_SetPsprite(player, PS_WEAPON, newstate);                   // 4
}

int P_CheckAmmo(int32_t player) {                                // 07 §2.5
    int w = READY(player);
    int am = AMMO_OF(w);
    int count = (w == WP_BFG) ? BFGCELLS : (w == WP_SUPERSHOTGUN) ? 2 : 1;
    if (am == AM_NOAMMO || ammo_get(player, am) >= count) return 1;
    // choose a new next weapon; the limits for the super shotgun and BFG are kept one too high
    int32_t own = player + P_WEAPONOWNED;
    int pw;
    if (G(own, WP_PLASMA) && ammo_get(player, AM_CELL) && !is_shareware) pw = WP_PLASMA;
    else if (G(own, WP_SUPERSHOTGUN) && ammo_get(player, AM_SHELL) > 2 && is_doom2) pw = WP_SUPERSHOTGUN;
    else if (G(own, WP_CHAINGUN) && ammo_get(player, AM_CLIP)) pw = WP_CHAINGUN;
    else if (G(own, WP_SHOTGUN) && ammo_get(player, AM_SHELL)) pw = WP_SHOTGUN;
    else if (ammo_get(player, AM_CLIP)) pw = WP_PISTOL;          // need not be owned
    else if (G(own, WP_CHAINSAW)) pw = WP_CHAINSAW;
    else if (G(own, WP_MISSILE) && ammo_get(player, AM_MISL)) pw = WP_MISSILE;
    else if (G(own, WP_BFG) && ammo_get(player, AM_CELL) > 40 && !is_shareware) pw = WP_BFG;
    else pw = WP_FIST;
    S(player, P_PENDINGWEAPON, pw);
    P_SetPsprite(player, PS_WEAPON, weaponinfo[READY(player)][WI_DOWN]);
    return 0;
}

static void P_FireWeapon(int32_t player) {                       // 07 §2.4
    if (!P_CheckAmmo(player)) return;                            // 1
    P_SetMobjState(PL_MO(player), S_PLAY_ATK1);                  // 2
    P_SetPsprite(player, PS_WEAPON, weaponinfo[READY(player)][WI_ATK]);   // 3
    P_NoiseAlert(PL_MO(player), PL_MO(player));                  // 4
}

void P_DropWeapon(int32_t player) {                              // 07 §7 step 3
    P_SetPsprite(player, PS_WEAPON, weaponinfo[READY(player)][WI_DOWN]);
}

static void A_WeaponReady(int32_t player, int pos) {             // 07 §2.3
    int32_t mo = PL_MO(player);
    int mst = G(mo, MO_STATE);
    if (mst == S_PLAY_ATK1 || mst == S_PLAY_ATK2) P_SetMobjState(mo, S_PLAY);     // 1
    if (READY(player) == WP_CHAINSAW && psp_state(player, pos) == S_SAW)          // 2
        S_StartSound(mo, SFX_SAWIDL);
    if (G(player, P_PENDINGWEAPON) != WP_NOCHANGE || !G(player, P_HEALTH)) {      // 3
        P_SetPsprite(player, PS_WEAPON, weaponinfo[READY(player)][WI_DOWN]);
        return;
    }
    if (G(player, P_CMD_BUTTONS) & BT_ATTACK) {                                   // 4
        if (!G(player, P_ATTACKDOWN) || (READY(player) != WP_MISSILE && READY(player) != WP_BFG)) {
            S(player, P_ATTACKDOWN, 1);
            P_FireWeapon(player);
            return;
        }
    } else
        S(player, P_ATTACKDOWN, 0);                                               // 5
    // 6. bob the weapon
    uint32_t angle = (128u * (uint32_t)leveltime) & FINEMASK;
    S(player, PSP_FIELD(pos, 2), FRACUNIT + FixedMul(G(player, P_BOB), finecosine(angle)));
    angle &= 8192 / 2 - 1;
    S(player, PSP_FIELD(pos, 3), WEAPONTOP + FixedMul(G(player, P_BOB), finesine(angle)));
}

static void A_ReFire(int32_t player) {                           // 07 §2.6
    if ((G(player, P_CMD_BUTTONS) & BT_ATTACK) && G(player, P_PENDINGWEAPON) == WP_NOCHANGE &&
        G(player, P_HEALTH)) {
        S(player, P_REFIRE, G(player, P_REFIRE) + 1);
        P_FireWeapon(player);
    } else {
        S(player, P_REFIRE, 0);
        P_CheckAmmo(player);
    }
}

static void A_Lower(int32_t player, int pos) {                   // 07 §2.2
    S(player, PSP_FIELD(pos, 3), G(player, PSP_FIELD(pos, 3)) + LOWERSPEED);
    if (G(player, PSP_FIELD(pos, 3)) < WEAPONBOTTOM) return;
    if (G(player, P_STATE) == PST_DEAD) {                        // 1
        S(player, PSP_FIELD(pos, 3), WEAPONBOTTOM);
        return;
    }
    if (!G(player, P_HEALTH)) {                                  // 2
        P_SetPsprite(player, PS_WEAPON, S_NULL);
        return;
    }
    S(player, P_READYWEAPON, G(player, P_PENDINGWEAPON));        // 3
    P_BringUpWeapon(player);
}

static void A_Raise(int32_t player, int pos) {                   // 07 §2.1 each raise state
    S(player, PSP_FIELD(pos, 3), G(player, PSP_FIELD(pos, 3)) - RAISESPEED);
    if (G(player, PSP_FIELD(pos, 3)) > WEAPONTOP) return;
    S(player, PSP_FIELD(pos, 3), WEAPONTOP);
    P_SetPsprite(player, PS_WEAPON, weaponinfo[READY(player)][WI_READY]);
}

static void A_GunFlash(int32_t player) {                         // 07 §2.7 showing the flash
    P_SetMobjState(PL_MO(player), S_PLAY_ATK2);
    P_SetPsprite(player, PS_FLASH, weaponinfo[READY(player)][WI_FLASH]);
}

// ======================= §3 attacks =======================
static void P_BulletSlope(int32_t mo) {                          // 07 §3.1 -> bulletslope
    uint32_t an = F(mo, MO_ANGLE);
    bulletslope = P_AimLineAttack(mo, an, 1024 * FRACUNIT);
    if (!linetarget) {
        an += 1u << 26;
        bulletslope = P_AimLineAttack(mo, an, 1024 * FRACUNIT);
        if (!linetarget) {
            an -= 2u << 26;
            bulletslope = P_AimLineAttack(mo, an, 1024 * FRACUNIT);
        }
    }
}

static void P_GunShot(int32_t mo, int accurate) {               // 07 §3.2: damage before spread
    int damage = 5 * (P_Random() % 3 + 1);
    uint32_t angle = F(mo, MO_ANGLE);
    if (!accurate) angle += P_Spread(18);
    P_LineAttack(mo, angle, MISSILERANGE, bulletslope, damage);
}

static void A_FirePistol(int32_t player) {                       // 07 §3.3
    int32_t mo = PL_MO(player);
    S_StartSound(mo, SFX_PISTOL);
    P_SetMobjState(mo, S_PLAY_ATK2);
    ammo_sub(player, AMMO_OF(READY(player)), 1);
    P_SetPsprite(player, PS_FLASH, weaponinfo[READY(player)][WI_FLASH]);
    P_BulletSlope(mo);
    P_GunShot(mo, !G(player, P_REFIRE));
}

static void A_FireShotgun(int32_t player) {
    int32_t mo = PL_MO(player);
    S_StartSound(mo, SFX_SHOTGN);
    P_SetMobjState(mo, S_PLAY_ATK2);
    ammo_sub(player, AMMO_OF(READY(player)), 1);
    P_SetPsprite(player, PS_FLASH, weaponinfo[READY(player)][WI_FLASH]);
    P_BulletSlope(mo);
    for (int i = 0; i < 7; i++) P_GunShot(mo, 0);
}

static void A_FireShotgun2(int32_t player) {
    int32_t mo = PL_MO(player);
    S_StartSound(mo, SFX_DSHTGN);
    P_SetMobjState(mo, S_PLAY_ATK2);
    ammo_sub(player, AMMO_OF(READY(player)), 2);
    P_SetPsprite(player, PS_FLASH, weaponinfo[READY(player)][WI_FLASH]);
    P_BulletSlope(mo);
    for (int i = 0; i < 20; i++) {                               // 5 draws per pellet
        int damage = 5 * (P_Random() % 3 + 1);
        uint32_t angle = F(mo, MO_ANGLE) + P_Spread(19);
        fixed_t s = (int32_t)((uint32_t)bulletslope + P_Spread(5));
        P_LineAttack(mo, angle, MISSILERANGE, s, damage);
    }
}

static void A_FireCGun(int32_t player, int pos) {
    int32_t mo = PL_MO(player);
    S_StartSound(mo, SFX_PISTOL);                                // heard even without ammo
    if (!ammo_get(player, AMMO_OF(READY(player)))) return;
    P_SetMobjState(mo, S_PLAY_ATK2);
    ammo_sub(player, AMMO_OF(READY(player)), 1);
    P_SetPsprite(player, PS_FLASH, weaponinfo[READY(player)][WI_FLASH] + psp_state(player, pos) - S_CHAIN1);
    P_BulletSlope(mo);
    P_GunShot(mo, !G(player, P_REFIRE));
}

static void A_Punch(int32_t player) {                            // 07 §3.4
    int32_t mo = PL_MO(player);
    int damage = (P_Random() % 10 + 1) << 1;
    if (G(player, P_POWERS + PW_STRENGTH)) damage *= 10;
    uint32_t angle = F(mo, MO_ANGLE) + P_Spread(18);
    fixed_t slope = P_AimLineAttack(mo, angle, MELEERANGE);
    P_LineAttack(mo, angle, MELEERANGE, slope, damage);
    if (linetarget) {                                            // depends on the aim only
        S_StartSound(mo, SFX_PUNCH);
        S(mo, MO_ANGLE, R_PointToAngle2(G(mo, MO_X), G(mo, MO_Y), G(linetarget, MO_X), G(linetarget, MO_Y)));
    }
}

static void A_Saw(int32_t player) {                              // 07 §3.5
    int32_t mo = PL_MO(player);
    int damage = 2 * (P_Random() % 10 + 1);
    uint32_t angle = F(mo, MO_ANGLE) + P_Spread(18);
    fixed_t slope = P_AimLineAttack(mo, angle, MELEERANGE + 1);
    P_LineAttack(mo, angle, MELEERANGE + 1, slope, damage);
    if (!linetarget) { S_StartSound(mo, SFX_SAWFUL); return; }
    S_StartSound(mo, SFX_SAWHIT);
    angle = R_PointToAngle2(G(mo, MO_X), G(mo, MO_Y), G(linetarget, MO_X), G(linetarget, MO_Y));
    uint32_t own = F(mo, MO_ANGLE);
    if (angle - own > ANG180) {
        if (angle - own < 0u - ANG90 / 20) own = angle + ANG90 / 21;
        else own -= ANG90 / 20;
    } else {
        if (angle - own > ANG90 / 20) own = angle - ANG90 / 21;
        else own += ANG90 / 20;
    }
    S(mo, MO_ANGLE, own);
    S(mo, MO_FLAGS, G(mo, MO_FLAGS) | MF_JUST_ATTACKED);
}

static void A_FireMissile(int32_t player) {                      // 07 §3.6
    ammo_sub(player, AMMO_OF(READY(player)), 1);
    P_SpawnPlayerMissile(PL_MO(player), MT_ROCKET);
}
static void A_FireBFG(int32_t player) {
    ammo_sub(player, AMMO_OF(READY(player)), BFGCELLS);
    P_SpawnPlayerMissile(PL_MO(player), MT_BFG_SHOT);
}
static void A_FirePlasma(int32_t player) {
    ammo_sub(player, AMMO_OF(READY(player)), 1);
    P_SetPsprite(player, PS_FLASH, weaponinfo[READY(player)][WI_FLASH] + (P_Random() & 1));
    P_SpawnPlayerMissile(PL_MO(player), MT_PLASMA_SHOT);
}

// 07 §3.7 BFG rays: an object action of the BFG shot (called from P_CallAction).
// The shooter may be missing: the aim then works as from x 0, y 0, z 0, height 0 (handled by
// P_AimLineAttack for t1 == 0) and the damage has no cause and no attacker.
void A_BFGSpray(int32_t mo) {
    int32_t src = G(mo, MO_TARGET);
    for (int i = 0; i < 40; i++) {
        uint32_t an = F(mo, MO_ANGLE) - ANG90 / 2 + (ANG90 / 40) * (uint32_t)i;
        P_AimLineAttack(src, an, 1024 * FRACUNIT);               // 1. from the shooter
        if (!linetarget) continue;                               // 2
        int32_t lt = linetarget;
        P_SpawnMobj(G(lt, MO_X), G(lt, MO_Y), (int32_t)((uint32_t)G(lt, MO_Z) + (uint32_t)(G(lt, MO_HEIGHT) >> 2)), MT_BFG_HIT);   // 3
        int damage = 0;                                          // 4
        for (int j = 0; j < 15; j++) damage += (P_Random() & 7) + 1;
        P_DamageMobj(lt, src, src, damage);                      // 5
    }
}

// ======================= weapon action dispatch (07 §10) =======================
void P_CallPspAction(int action, int32_t player, int position) {
    int32_t mo = PL_MO(player);
    switch (action) {
    case ACT_WEAPON_READY:          A_WeaponReady(player, position); break;
    case ACT_RAISE_WEAPON:          A_Raise(player, position); break;
    case ACT_LOWER_WEAPON:          A_Lower(player, position); break;
    case ACT_REFIRE:                A_ReFire(player); break;
    case ACT_CHECK_RELOAD:          P_CheckAmmo(player); break;
    case ACT_GUN_FLASH:             A_GunFlash(player); break;
    case ACT_LIGHT_OFF:             S(player, P_EXTRALIGHT, 0); break;
    case ACT_LIGHT_1:               S(player, P_EXTRALIGHT, 1); break;
    case ACT_LIGHT_2:               S(player, P_EXTRALIGHT, 2); break;
    case ACT_PUNCH:                 A_Punch(player); break;
    case ACT_SAW:                   A_Saw(player); break;
    case ACT_FIRE_PISTOL:           A_FirePistol(player); break;
    case ACT_FIRE_SHOTGUN:          A_FireShotgun(player); break;
    case ACT_FIRE_SUPER_SHOTGUN:    A_FireShotgun2(player); break;
    case ACT_FIRE_CHAINGUN:         A_FireCGun(player, position); break;
    case ACT_OPEN_SUPER_SHOTGUN:    S_StartSound(mo, SFX_DBOPN); break;
    case ACT_LOAD_SUPER_SHOTGUN:    S_StartSound(mo, SFX_DBLOAD); break;
    case ACT_CLOSE_SUPER_SHOTGUN:   S_StartSound(mo, SFX_DBCLS); A_ReFire(player); break;
    case ACT_FIRE_ROCKET:           A_FireMissile(player); break;
    case ACT_FIRE_PLASMA:           A_FirePlasma(player); break;
    case ACT_BFG_CHARGE_SOUND:      S_StartSound(mo, SFX_BFG); break;
    case ACT_FIRE_BFG:              A_FireBFG(player); break;
    default:
        // Object actions (ch 06 §12) never appear in weapon states; actions can't be patched (15 §3).
        break;
    }
}
