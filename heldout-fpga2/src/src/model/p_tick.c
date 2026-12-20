// p_tick.c -- one tic of the level: ch 01 §3.1 "the level" / ch 04 §1.1, and the run of all
// objects and movers in order of creation.  C reference model (testbench only). GPLv2.
//
// REGISTERS: none (uses paused, menuactive, netgame, demoplayback, consoleplayer, leveltime).
#include "game.h"

// 04 §1.1 step 2: every object and mover takes its turn, in order of creation.
// A removed thinker is unlinked when the run reaches it and its slot becomes free; the run then
// goes on with the TH_NEXT the removed thinker still holds.
void P_RunThinkers(void) {
    int32_t th = G(THCAP, TH_NEXT);
    while (th != THCAP) {
        int kind = G(th, TH_KIND);
        if (kind == TK_REMOVED) {
            int32_t next = G(th, TH_NEXT), prev = G(th, TH_PREV);
            S(next, TH_PREV, prev);
            S(prev, TH_NEXT, next);
            S(th, TH_KIND, TK_FREE);      // other fields keep their values (04 §1.3)
        } else if (kind == TK_MOBJ) {
            P_MobjThinker(th);
        } else if (kind != TK_FREE) {
            T_RunMover(th);               // doors, floors, ceilings, lifts, lights (ch 08)
        }
        th = G(th, TH_NEXT);              // read after the turn (a new thinker is at the tail)
    }
}

// 01 §3.1 "the level" steps 1..7 (04 §1.1)
void P_Ticker(void) {
    if (paused) return;                                                    // step 1
    // step 2: menu open stops the level, except network game, playback, or the mark raw 1
    if (!netgame && menuactive && !demoplayback && G(PLAYERP(consoleplayer), P_VIEWZ) != 1) return;
    for (int i = 0; i < 4; i++)                                            // step 3
        if (G(PLAYERP(i), P_INGAME)) P_PlayerThink(PLAYERP(i));
    P_RunThinkers();                                                       // step 4
    P_UpdateSpecials();                                                    // step 5 (timer, anims, scrolls, buttons)
    P_RespawnSpecials();                                                   // step 6
    leveltime++;                                                           // step 7
}
