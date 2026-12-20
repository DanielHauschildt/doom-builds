// p_inter.c -- getting things, items, damage and death (spec chapter 07 §4-§7). GPLv2.
// C reference model (testbench only); hardware-shaped, see README.md.
//
// REGISTERS: none of its own. Uses gameskill, netgame, deathmatch, consoleplayer, is_doom2.
#include "game.h"

#define BONUSADD 6
static const int clipammo[NUMAMMO] = { 10, 4, 20, 1 };          // 07 §0.2 one load

// sprite numbers of the items (sprites.json), 07 §5.2: the sprite decides, not the type
enum { SPR_ARM1 = 55, SPR_ARM2 = 56, SPR_BON1 = 60, SPR_BON2 = 61, SPR_BKEY = 62, SPR_RKEY = 63,
       SPR_YKEY = 64, SPR_BSKU = 65, SPR_RSKU = 66, SPR_YSKU = 67, SPR_STIM = 68, SPR_MEDI = 69,
       SPR_SOUL = 70, SPR_PINV = 71, SPR_PSTR = 72, SPR_PINS = 73, SPR_MEGA = 74, SPR_SUIT = 75,
       SPR_PMAP = 76, SPR_PVIS = 77, SPR_CLIP = 78, SPR_AMMO = 79, SPR_ROCK = 80, SPR_BROK = 81,
       SPR_CELL = 82, SPR_CELP = 83, SPR_SHEL = 84, SPR_SBOX = 85, SPR_BPAK = 86, SPR_BFUG = 87,
       SPR_MGUN = 88, SPR_CSAW = 89, SPR_LAUN = 90, SPR_PLAS = 91, SPR_SHOT = 92, SPR_SGN2 = 93 };

#define INVULNTICS (30 * 35)
#define INVISTICS  (60 * 35)
#define INFRATICS  (120 * 35)
#define IRONTICS   (60 * 35)

static int32_t mo_sector(int32_t mo) { return G(G(mo, MO_SUBSEC), SS_SECTOR); }

// ======================= §4 getting things =======================
int P_GiveAmmo(int32_t player, int ammo, int num) {             // 07 §4.1
    if (ammo == AM_NOAMMO) return 0;                             // 1
    if (ammo < 0 || ammo > NUMAMMO) I_Error("P_GiveAmmo: bad type %i", ammo);
    if (G(player, P_AMMO + ammo) == G(player, P_MAXAMMO + ammo)) return 0;   // exactly the maximum
    if (num) num *= clipammo[ammo];                              // loads; 0 = half a load
    else num = clipammo[ammo] / 2;
    if (gameskill == 0 || gameskill == 4) num <<= 1;             // 2
    int oldammo = G(player, P_AMMO + ammo);                      // 3
    S(player, P_AMMO + ammo, oldammo + num);
    if (G(player, P_AMMO + ammo) > G(player, P_MAXAMMO + ammo))
        S(player, P_AMMO + ammo, G(player, P_MAXAMMO + ammo));
    if (oldammo) return 1;                                       // 4. only if none before
    int rw = G(player, P_READYWEAPON);
    int32_t own = player + P_WEAPONOWNED;
    switch (ammo) {
    case AM_CLIP:
        if (rw == WP_FIST) S(player, P_PENDINGWEAPON, G(own, WP_CHAINGUN) ? WP_CHAINGUN : WP_PISTOL);
        break;
    case AM_SHELL:
        if ((rw == WP_FIST || rw == WP_PISTOL) && G(own, WP_SHOTGUN)) S(player, P_PENDINGWEAPON, WP_SHOTGUN);
        break;
    case AM_CELL:
        if ((rw == WP_FIST || rw == WP_PISTOL) && G(own, WP_PLASMA)) S(player, P_PENDINGWEAPON, WP_PLASMA);
        break;
    case AM_MISL:
        if (rw == WP_FIST && G(own, WP_MISSILE)) S(player, P_PENDINGWEAPON, WP_MISSILE);
        break;
    }
    return 1;
}

static int P_GiveWeapon(int32_t player, int weapon, int dropped) {   // 07 §4.2
    int am = weaponinfo[weapon][WI_AMMO];
    if (netgame && deathmatch != 2 && !dropped) {                // placed weapon, network game
        if (G(player, P_WEAPONOWNED + weapon)) return 0;
        S(player, P_BONUSCOUNT, G(player, P_BONUSCOUNT) + BONUSADD);
        S(player, P_WEAPONOWNED + weapon, 1);
        P_GiveAmmo(player, am, deathmatch ? 5 : 2);
        S(player, P_PENDINGWEAPON, weapon);
        if (player == PLAYERP(consoleplayer)) S_StartSound(0, SFX_WPNUP);
        return 0;                                                // always refused in the end
    }
    int gaveammo = 0, gaveweapon;
    if (am != AM_NOAMMO) gaveammo = P_GiveAmmo(player, am, dropped ? 1 : 2);   // 1
    if (G(player, P_WEAPONOWNED + weapon)) gaveweapon = 0;      // 2
    else {
        gaveweapon = 1;
        S(player, P_WEAPONOWNED + weapon, 1);
        S(player, P_PENDINGWEAPON, weapon);
    }
    return gaveweapon || gaveammo;                               // 3
}

int P_GiveBody(int32_t player, int num) {                        // 07 §4.3 health
    if (G(player, P_HEALTH) >= 100) return 0;
    int h = G(player, P_HEALTH) + num;
    if (h > 100) h = 100;
    S(player, P_HEALTH, h);
    S(G(player, P_MO), MO_HEALTH, h);                            // the player's body
    return 1;
}

static int P_GiveArmor(int32_t player, int armortype) {          // 07 §4.3 armor
    int hits = armortype * 100;
    if (G(player, P_ARMOR) >= hits) return 0;
    S(player, P_ARMORTYPE, armortype);
    S(player, P_ARMOR, hits);
    return 1;
}

static void P_GiveCard(int32_t player, int card) {               // 07 §4.3 key: flash is SET to 6
    if (G(player, P_CARDS + card)) return;
    S(player, P_BONUSCOUNT, BONUSADD);
    S(player, P_CARDS + card, 1);
}

int P_GivePower(int32_t player, int power) {                    // 07 §4.3 powers
    switch (power) {
    case PW_INVULNERABILITY: S(player, P_POWERS + power, INVULNTICS); return 1;
    case PW_INVISIBILITY:
        S(player, P_POWERS + power, INVISTICS);
        S(G(player, P_MO), MO_FLAGS, G(G(player, P_MO), MO_FLAGS) | MF_SHADOWED);
        return 1;
    case PW_INFRARED: S(player, P_POWERS + power, INFRATICS); return 1;
    case PW_IRONFEET: S(player, P_POWERS + power, IRONTICS); return 1;
    case PW_STRENGTH:
        P_GiveBody(player, 100);                                 // refusal doesn't matter
        S(player, P_POWERS + power, 1);
        return 1;
    }
    if (G(player, P_POWERS + power)) return 0;                   // computer map
    S(player, P_POWERS + power, 1);
    return 1;
}

// ======================= §5 items =======================
static int give_key(int32_t player, int card, int txt) {        // 07 §5.2 keys; returns 1 to go on
    if (!G(player, P_CARDS + card)) P_SetMessage(player, txt);  // message only if new
    P_GiveCard(player, card);
    return !netgame;                                             // network game: that is all
}

void P_TouchSpecialThing(int32_t special, int32_t toucher) {    // 07 §5.1
    int32_t delta = (int32_t)((uint32_t)G(special, MO_Z) - (uint32_t)G(toucher, MO_Z));
    if (delta > G(toucher, MO_HEIGHT) || delta < -8 * FRACUNIT) return;   // 1
    int sound = SFX_ITEMUP;
    int32_t player = G(toucher, MO_PLAYER);
    if (G(toucher, MO_HEALTH) <= 0) return;                      // 2
    if (!player) return;  // only players carry the "picks up items" flag (the original would crash)
    int dropped = (G(special, MO_FLAGS) & MF_DROPPED) != 0;
    int32_t pmo = G(player, P_MO);
    int h;
    switch (G(special, MO_SPRITE)) {                             // 3. effect (§5.2), 4. message
    case SPR_ARM1:
        if (!P_GiveArmor(player, 1)) return;
        P_SetMessage(player, TXT_PICKUP_GREEN_ARMOR); break;
    case SPR_ARM2:
        if (!P_GiveArmor(player, 2)) return;
        P_SetMessage(player, TXT_PICKUP_BLUE_ARMOR); break;
    case SPR_BON1:                                               // health bonus, never refused
        h = G(player, P_HEALTH) + 1;
        if (h > 200) h = 200;
        S(player, P_HEALTH, h);
        S(pmo, MO_HEALTH, h);
        P_SetMessage(player, TXT_PICKUP_HEALTH_BONUS); break;
    case SPR_BON2:                                               // armor bonus, never refused
        h = G(player, P_ARMOR) + 1;
        if (h > 200) h = 200;
        S(player, P_ARMOR, h);
        if (!G(player, P_ARMORTYPE)) S(player, P_ARMORTYPE, 1);
        P_SetMessage(player, TXT_PICKUP_ARMOR_BONUS); break;
    case SPR_SOUL:
        h = G(player, P_HEALTH) + 100;
        if (h > 200) h = 200;
        S(player, P_HEALTH, h);
        S(pmo, MO_HEALTH, h);
        P_SetMessage(player, TXT_PICKUP_SOULSPHERE);
        sound = SFX_GETPOW; break;
    case SPR_MEGA:
        if (!is_doom2) return;
        S(player, P_HEALTH, 200);
        S(pmo, MO_HEALTH, 200);
        P_GiveArmor(player, 2);
        P_SetMessage(player, TXT_PICKUP_MEGASPHERE);
        sound = SFX_GETPOW; break;
    // keys
    case SPR_BKEY: if (!give_key(player, IT_BLUECARD, TXT_PICKUP_BLUE_KEYCARD)) return; break;
    case SPR_YKEY: if (!give_key(player, IT_YELLOWCARD, TXT_PICKUP_YELLOW_KEYCARD)) return; break;
    case SPR_RKEY: if (!give_key(player, IT_REDCARD, TXT_PICKUP_RED_KEYCARD)) return; break;
    case SPR_BSKU: if (!give_key(player, IT_BLUESKULL, TXT_PICKUP_BLUE_SKULL_KEY)) return; break;
    case SPR_YSKU: if (!give_key(player, IT_YELLOWSKULL, TXT_PICKUP_YELLOW_SKULL_KEY)) return; break;
    case SPR_RSKU: if (!give_key(player, IT_REDSKULL, TXT_PICKUP_RED_SKULL_KEY)) return; break;
    // medikits
    case SPR_STIM:
        if (!P_GiveBody(player, 10)) return;
        P_SetMessage(player, TXT_PICKUP_STIMPACK); break;
    case SPR_MEDI:
        if (!P_GiveBody(player, 25)) return;
        // health checked AFTER healing: GOTMEDINEED never appears (kept mistake)
        P_SetMessage(player, G(player, P_HEALTH) < 25 ? TXT_PICKUP_MEDIKIT_WHEN_BADLY_HURT : TXT_PICKUP_MEDIKIT);
        break;
    // powers
    case SPR_PINV:
        if (!P_GivePower(player, PW_INVULNERABILITY)) return;
        P_SetMessage(player, TXT_PICKUP_INVULNERABILITY); sound = SFX_GETPOW; break;
    case SPR_PSTR:
        if (!P_GivePower(player, PW_STRENGTH)) return;
        P_SetMessage(player, TXT_PICKUP_BERSERK_PACK);
        if (G(player, P_READYWEAPON) != WP_FIST) S(player, P_PENDINGWEAPON, WP_FIST);
        sound = SFX_GETPOW; break;
    case SPR_PINS:
        if (!P_GivePower(player, PW_INVISIBILITY)) return;
        P_SetMessage(player, TXT_PICKUP_PARTIAL_INVISIBILITY); sound = SFX_GETPOW; break;
    case SPR_SUIT:
        if (!P_GivePower(player, PW_IRONFEET)) return;
        P_SetMessage(player, TXT_PICKUP_RADIATION_SUIT); sound = SFX_GETPOW; break;
    case SPR_PMAP:
        if (!P_GivePower(player, PW_ALLMAP)) return;
        P_SetMessage(player, TXT_PICKUP_COMPUTER_MAP); sound = SFX_GETPOW; break;
    case SPR_PVIS:
        if (!P_GivePower(player, PW_INFRARED)) return;
        P_SetMessage(player, TXT_PICKUP_LIGHT_VISOR); sound = SFX_GETPOW; break;
    // ammo
    case SPR_CLIP:
        if (dropped) { if (!P_GiveAmmo(player, AM_CLIP, 0)) return; }   // half a load
        else { if (!P_GiveAmmo(player, AM_CLIP, 1)) return; }
        P_SetMessage(player, TXT_PICKUP_CLIP); break;
    case SPR_AMMO:
        if (!P_GiveAmmo(player, AM_CLIP, 5)) return;
        P_SetMessage(player, TXT_PICKUP_BOX_OF_BULLETS); break;
    case SPR_ROCK:
        if (!P_GiveAmmo(player, AM_MISL, 1)) return;
        P_SetMessage(player, TXT_PICKUP_ROCKET); break;
    case SPR_BROK:
        if (!P_GiveAmmo(player, AM_MISL, 5)) return;
        P_SetMessage(player, TXT_PICKUP_BOX_OF_ROCKETS); break;
    case SPR_CELL:
        if (!P_GiveAmmo(player, AM_CELL, 1)) return;
        P_SetMessage(player, TXT_PICKUP_ENERGY_CELL); break;
    case SPR_CELP:
        if (!P_GiveAmmo(player, AM_CELL, 5)) return;
        P_SetMessage(player, TXT_PICKUP_CELL_PACK); break;
    case SPR_SHEL:
        if (!P_GiveAmmo(player, AM_SHELL, 1)) return;
        P_SetMessage(player, TXT_PICKUP_SHELLS); break;
    case SPR_SBOX:
        if (!P_GiveAmmo(player, AM_SHELL, 5)) return;
        P_SetMessage(player, TXT_PICKUP_BOX_OF_SHELLS); break;
    case SPR_BPAK:                                               // never refused
        if (!G(player, P_BACKPACK)) {
            for (int i = 0; i < NUMAMMO; i++) S(player, P_MAXAMMO + i, G(player, P_MAXAMMO + i) * 2);
            S(player, P_BACKPACK, 1);
        }
        for (int i = 0; i < NUMAMMO; i++) P_GiveAmmo(player, i, 1);
        P_SetMessage(player, TXT_PICKUP_BACKPACK); break;
    // weapons
    case SPR_BFUG:
        if (!P_GiveWeapon(player, WP_BFG, 0)) return;
        P_SetMessage(player, TXT_PICKUP_BFG); sound = SFX_WPNUP; break;
    case SPR_MGUN:
        if (!P_GiveWeapon(player, WP_CHAINGUN, dropped)) return;
        P_SetMessage(player, TXT_PICKUP_CHAINGUN); sound = SFX_WPNUP; break;
    case SPR_CSAW:
        if (!P_GiveWeapon(player, WP_CHAINSAW, 0)) return;
        P_SetMessage(player, TXT_PICKUP_CHAINSAW); sound = SFX_WPNUP; break;
    case SPR_LAUN:
        if (!P_GiveWeapon(player, WP_MISSILE, 0)) return;
        P_SetMessage(player, TXT_PICKUP_ROCKET_LAUNCHER); sound = SFX_WPNUP; break;
    case SPR_PLAS:
        if (!P_GiveWeapon(player, WP_PLASMA, 0)) return;
        P_SetMessage(player, TXT_PICKUP_PLASMA_RIFLE); sound = SFX_WPNUP; break;
    case SPR_SHOT:
        if (!P_GiveWeapon(player, WP_SHOTGUN, dropped)) return;
        P_SetMessage(player, TXT_PICKUP_SHOTGUN); sound = SFX_WPNUP; break;
    case SPR_SGN2:
        if (!P_GiveWeapon(player, WP_SUPERSHOTGUN, dropped)) return;
        P_SetMessage(player, TXT_PICKUP_SUPER_SHOTGUN); sound = SFX_WPNUP; break;
    default:
        I_Error("P_SpecialThing: Unknown gettable thing");
    }
    if (G(special, MO_FLAGS) & MF_COUNTS_AS_ITEM)                // 5
        S(player, P_ITEMCOUNT, G(player, P_ITEMCOUNT) + 1);
    P_RemoveMobj(special);                                       // 6
    S(player, P_BONUSCOUNT, G(player, P_BONUSCOUNT) + BONUSADD); // 7
    if (player == PLAYERP(consoleplayer)) S_StartSound(0, sound);   // 8. full volume
}

// ======================= §7 death =======================
void P_KillMobj(int32_t source, int32_t target) {
    // 1. flags and height
    int32_t fl = G(target, MO_FLAGS) & ~(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
    if (G(target, MO_TYPE) != MT_LOST_SOUL) fl &= ~MF_NO_GRAVITY;
    fl |= MF_CORPSE | MF_CROSSES_LEDGES;
    S(target, MO_FLAGS, fl);
    S(target, MO_HEIGHT, G(target, MO_HEIGHT) >> 2);
    // 2. credit
    int32_t tplayer = G(target, MO_PLAYER);
    if (source && G(source, MO_PLAYER)) {
        int32_t sp = G(source, MO_PLAYER);
        if (G(target, MO_FLAGS) & MF_COUNTS_AS_KILL) S(sp, P_KILLCOUNT, G(sp, P_KILLCOUNT) + 1);
        if (tplayer) {
            int32_t f = sp + P_FRAGS + G(tplayer, P_INDEX);
            WR(f, RD(f) + 1);
        }
    } else if (!netgame && (G(target, MO_FLAGS) & MF_COUNTS_AS_KILL)) {
        S(PLAYERP(0), P_KILLCOUNT, G(PLAYERP(0), P_KILLCOUNT) + 1);
    }
    // 3. the victim belongs to a player
    if (tplayer) {
        if (!source) {
            int32_t f = tplayer + P_FRAGS + G(tplayer, P_INDEX);
            WR(f, RD(f) + 1);
        }
        S(target, MO_FLAGS, G(target, MO_FLAGS) & ~MF_SOLID);
        S(tplayer, P_STATE, PST_DEAD);
        P_DropWeapon(tplayer);
        // local player with the automap open: it closes.
        // TODO(actors): automap not modelled (flow.h automapactive is always 0); AM_Stop has no hook yet.
        if (tplayer == PLAYERP(consoleplayer) && automapactive) automapactive = 0;
    }
    // 4. gib or death state; its action runs now
    int type = G(target, MO_TYPE);
    if (G(target, MO_HEALTH) < -mobjinfo[type][MI_HEALTH] && mobjinfo[type][MI_GIB_STATE])
        P_SetMobjState(target, mobjinfo[type][MI_GIB_STATE]);
    else
        P_SetMobjState(target, mobjinfo[type][MI_DEATH_STATE]);
    // 5. shorten the duration (also an endless one)
    S(target, MO_TICS, G(target, MO_TICS) - (P_Random() & 3));
    if (G(target, MO_TICS) < 1) S(target, MO_TICS, 1);
    // 6. drops
    int item;
    switch (type) {
    case MT_SS_SOLDIER:
    case MT_ZOMBIEMAN:  item = MT_CLIP; break;
    case MT_SHOTGUN_GUY: item = MT_SHOTGUN_PICKUP; break;
    case MT_CHAINGUNNER: item = MT_CHAINGUN_PICKUP; break;
    default: return;
    }
    int32_t mo = P_SpawnMobj(G(target, MO_X), G(target, MO_Y), ONFLOORZ, item);
    S(mo, MO_FLAGS, G(mo, MO_FLAGS) | MF_DROPPED);
}

// ======================= §6 dealing damage =======================
void P_DamageMobj(int32_t target, int32_t inflictor, int32_t source, int damage) {
    if (!(G(target, MO_FLAGS) & MF_SHOOTABLE)) return;           // 1
    if (G(target, MO_HEALTH) <= 0) return;
    if (G(target, MO_FLAGS) & MF_CHARGING) {                     // 2
        S(target, MO_MOMX, 0); S(target, MO_MOMY, 0); S(target, MO_MOMZ, 0);
    }
    int32_t player = G(target, MO_PLAYER);
    if (player && gameskill == 0) damage >>= 1;                  // 3. easiest skill
    // 4. push (§6.1)
    if (inflictor && !(G(target, MO_FLAGS) & MF_NO_CLIPPING) &&
        (!source || !G(source, MO_PLAYER) || G(G(source, MO_PLAYER), P_READYWEAPON) != WP_CHAINSAW)) {
        uint32_t ang = R_PointToAngle2(G(inflictor, MO_X), G(inflictor, MO_Y), G(target, MO_X), G(target, MO_Y));
        // 32-bit product wraps, division cuts toward zero (kept overflow)
        int32_t thrust = (int32_t)((uint32_t)damage * (uint32_t)(FRACUNIT >> 3) * 100u)
                         / mobjinfo[G(target, MO_TYPE)][MI_MASS];
        if (damage < 40 && damage > G(target, MO_HEALTH) &&
            (int32_t)((uint32_t)G(target, MO_Z) - (uint32_t)G(inflictor, MO_Z)) > 64 * FRACUNIT &&
            (P_Random() & 1)) {                                  // falling forward
            ang += ANG180;
            thrust = (int32_t)((uint32_t)thrust * 4u);
        }
        ang >>= ANGLETOFINESHIFT;
        S(target, MO_MOMX, (uint32_t)G(target, MO_MOMX) + (uint32_t)FixedMul(thrust, finecosine(ang)));
        S(target, MO_MOMY, (uint32_t)G(target, MO_MOMY) + (uint32_t)FixedMul(thrust, finesine(ang)));
    }
    // 5. the player's part (§6.2)
    if (player) {
        if (G(mo_sector(target), SEC_SPECIAL) == 11 && damage >= G(target, MO_HEALTH))   // 1
            damage = G(target, MO_HEALTH) - 1;
        if (damage < 1000 && ((G(player, P_CHEATS) & CF_GODMODE) || G(player, P_POWERS + PW_INVULNERABILITY)))
            return;                                              // 2
        if (G(player, P_ARMORTYPE)) {                            // 3. armor
            int saved = (G(player, P_ARMORTYPE) == 1) ? damage / 3 : damage / 2;
            if (G(player, P_ARMOR) <= saved) {
                saved = G(player, P_ARMOR);
                S(player, P_ARMORTYPE, 0);
            }
            S(player, P_ARMOR, G(player, P_ARMOR) - saved);
            damage -= saved;
        }
        int h = G(player, P_HEALTH) - damage;                    // 4
        if (h < 0) h = 0;
        S(player, P_HEALTH, h);
        S(player, P_ATTACKER, source);                           // 5
        int dc = G(player, P_DAMAGECOUNT) + damage;              // 6
        if (dc > 100) dc = 100;
        S(player, P_DAMAGECOUNT, dc);
    }
    // 6. the victim's own health
    S(target, MO_HEALTH, G(target, MO_HEALTH) - damage);
    if (G(target, MO_HEALTH) <= 0) {
        P_KillMobj(source, target);
        return;
    }
    // 7. pain: the draw is always made
    int type = G(target, MO_TYPE);
    if (P_Random() < mobjinfo[type][MI_PAIN_CHANCE] && !(G(target, MO_FLAGS) & MF_CHARGING)) {
        S(target, MO_FLAGS, G(target, MO_FLAGS) | MF_JUST_HURT);
        P_SetMobjState(target, mobjinfo[type][MI_PAIN_STATE]);
    }
    S(target, MO_REACTION, 0);                                   // 8
    // 9. revenge
    if ((!G(target, MO_THRESHOLD) || type == MT_ARCH_VILE) && source && source != target &&
        G(source, MO_TYPE) != MT_ARCH_VILE) {
        S(target, MO_TARGET, source);
        S(target, MO_THRESHOLD, 100);
        if (G(target, MO_STATE) == mobjinfo[type][MI_FIRST_STATE] && mobjinfo[type][MI_SEE_STATE] != S_NULL)
            P_SetMobjState(target, mobjinfo[type][MI_SEE_STATE]);
    }
}
