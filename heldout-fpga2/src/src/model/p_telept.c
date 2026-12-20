// p_telept.c -- chapter 08 §9: teleport.  C reference model (testbench only).  GPLv2.
//
// REGISTERS: none
#include "game.h"

// side = the side the object came from; only front -> back teleports.
int EV_Teleport(int32_t line, int side, int32_t thing) {
    if (G(thing, MO_FLAGS) & MF_MISSILE) return 0;      // missiles never teleport
    if (side == 1) return 0;                            // from the back nothing happens
    int tag = G(line, LN_TAG);
    for (int i = 0; i < numsectors; i++) {               // step 1: tagged sectors in map order
        if (G(SECP(i), SEC_TAG) != tag) continue;
        // first teleport destination, in order of creation, whose center lies in sector i
        for (int32_t th = G(THCAP, TH_NEXT); th != THCAP; th = G(th, TH_NEXT)) {
            if (G(th, TH_KIND) != TK_MOBJ) continue;
            int32_t m = th;
            if (G(m, MO_TYPE) != MT_TELEPORT_DESTINATION) continue;
            if (G(G(m, MO_SUBSEC), SS_SECTOR) != SECP(i)) continue;
            fixed_t oldx = G(thing, MO_X), oldy = G(thing, MO_Y), oldz = G(thing, MO_Z);
            if (!P_TeleportMove(thing, G(m, MO_X), G(m, MO_Y))) return 0;   // step 2
            S(thing, MO_Z, G(thing, MO_FLOORZ));                             // step 3
            int32_t player = G(thing, MO_PLAYER);
            if (player) S(player, P_VIEWZ, (uint32_t)G(thing, MO_Z) + (uint32_t)G(player, P_VIEWHEIGHT));
            int32_t fog = P_SpawnMobj(oldx, oldy, oldz, MT_TELEPORT_FOG);    // step 4 (one draw)
            S_StartSound(fog, SFX_TELEPT);
            unsigned an = (uint32_t)G(m, MO_ANGLE) >> ANGLETOFINESHIFT;     // step 5
            fog = P_SpawnMobj((uint32_t)G(m, MO_X) + 20u * (uint32_t)finecosine(an),
                              (uint32_t)G(m, MO_Y) + 20u * (uint32_t)finesine(an),
                              G(thing, MO_Z), MT_TELEPORT_FOG);
            S_StartSound(fog, SFX_TELEPT);
            if (player) S(thing, MO_REACTION, 18);                          // step 6
            S(thing, MO_ANGLE, G(m, MO_ANGLE));                             // step 7
            S(thing, MO_MOMX, 0); S(thing, MO_MOMY, 0); S(thing, MO_MOMZ, 0);
            return 1;
        }
        // no destination in this sector: go on with the next tagged sector
    }
    return 0;
}
