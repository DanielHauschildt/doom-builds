// actors.h -- extra shared declarations of this area (see README.md). GPLv2.
// Area "actors": p_enemy.c (ch 06), p_pspr.c (ch 07 §1-§3), p_inter.c (ch 07 §4-§7), p_user.c (ch 04 §9).
#pragma once
// included from game.h; do not include game.h here except for types

// ---------------- state numbers used by rules (states.json; no generated names exist) ----------------
#define S_NULL            0
#define S_LIGHTDONE       1     // flash end
#define S_SAW             67    // chainsaw ready (not "chainsaw ready 2")
#define S_CHAIN1          52    // chaingun fire 1
#define S_PLAY            149   // player
#define S_PLAY_RUN1       150   // player chase 1 .. 153 player chase 4
#define S_PLAY_ATK1       154   // player attack 1
#define S_PLAY_ATK2       155   // player attack 2
#define S_VILE_HEAL1      266   // arch-vile heal 1
#define S_BRAINEXPLODE1   799   // Icon explosion 1

// ---------------- weapons / ammo / powers / cards (ch 07 §0, layout.vh player record) ----------------
enum { WP_FIST = 0, WP_PISTOL, WP_SHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG, WP_CHAINSAW,
       WP_SUPERSHOTGUN, WP_NOCHANGE = 10 };
enum { AM_CLIP = 0, AM_SHELL, AM_CELL, AM_MISL, NUMAMMO = 4, AM_NOAMMO = 5 };
enum { PW_INVULNERABILITY = 0, PW_STRENGTH, PW_INVISIBILITY, PW_IRONFEET, PW_ALLMAP, PW_INFRARED };
enum { IT_BLUECARD = 0, IT_YELLOWCARD, IT_REDCARD, IT_BLUESKULL, IT_YELLOWSKULL, IT_REDSKULL };
enum { PST_LIVE = 0, PST_DEAD = 1, PST_REBORN = 2 };              // P_STATE
enum { CF_NOCLIP = 1, CF_GODMODE = 2, CF_NOMOMENTUM = 4 };        // P_CHEATS
enum { BT_ATTACK = 1, BT_USE = 2, BT_CHANGE = 4, BT_WEAPONMASK = 8 + 16 + 32, BT_WEAPONSHIFT = 3,
       BT_SPECIAL = 128 };                                         // ch 04 §9.1
enum { PS_WEAPON = 0, PS_FLASH = 1 };                              // psprite positions
#define PSP_FIELD(pos, f) (P_PSP0_STATE + 4 * (pos) + (f))         // f: 0 state, 1 tics, 2 sx, 3 sy

// Last-boss rules (06 §7.1) use EV_DoFloorTag/EV_DoDoorTag and FLOOR_*/DOOR_* from sectors.h.

// ---------------- shared helpers of this area ----------------
// ch 00 §3 "spread n": two draws, (first - second) * 2^n, to be added with wraparound.
static inline uint32_t P_Spread(int n) {
    int a = P_Random();
    int b = P_Random();
    return (uint32_t)(a - b) << n;
}

// p_inter.c
int  P_GiveAmmo(int32_t player, int ammo, int num);          // 07 §4.1
int  P_GiveBody(int32_t player, int num);                    // 07 §4.3 health
// p_pspr.c
void P_BringUpWeapon(int32_t player);                        // 07 §2.1
int  P_CheckAmmo(int32_t player);                            // 07 §2.5
void A_BFGSpray(int32_t mo);                                 // 07 §3.7 (object action)
// p_enemy.c
int  P_LookForPlayers(int32_t actor, int allaround);         // 06 §2.1
void A_FaceTarget(int32_t actor);                            // 06 §6.1
