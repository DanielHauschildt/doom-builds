// world.h -- extra shared declarations of this area (see README.md). GPLv2.
// Area "world": p_setup.c, p_mobj.c, p_tick.c, p_maputl.c, p_map.c, p_sight.c (ch 03, 04, 05).
#pragma once
// included from game.h; do not include game.h here except for types

// ---- grid constants (ch 03 §2.10, ch 05 §2) ----
#define MAPBLOCKSHIFT 23                 // 128 units = 1 << 23 raw
#define MAPBTOFRAC    7                  // raw >> 7 = position in cells, fixed point
#define MAPBLOCKSIZE  (128 * FRACUNIT)
#define MAXRADIUS     (32 * FRACUNIT)    // margin of 05 §3.1 step 3 and 03 §2.8
#define BLOCKLINKS_CELLS 262144          // size of the BLOCKLINKS region (layout.vh)

// ---- scratch 8-word ST_* record used to hand one THINGS entry to P_SpawnMapThing ----
// (inside the 256 words reserved at DUMMYSEC_BASE; the made-up sector uses the first 32)
#define MAPTHING_SCRATCH (DUMMYSEC_BASE + 64)

// ---- intercepts (ch 05 §7), records of 4 words at INTERCEPT_BASE ----
#define IC_FRAC    0
#define IC_ISALINE 1
#define IC_PTR     2
#define MAXINTERCEPTS_XM 4096            // XM capacity (not the original's 128: 05 §14.2 says none is lost)
extern int32_t intercept_n;              // REGISTER: number of crossings collected by the current trace
extern divline_t trace;                  // REGISTER: the current trace (05 §7), start moved per §7.1
#define PT_ADDLINES  1
#define PT_ADDTHINGS 2
int P_PathTraverse(fixed_t x1, fixed_t y1, fixed_t x2, fixed_t y2, int flags, int (*trav)(int32_t ic));
int P_TraverseIntercepts(int (*func)(int32_t ic), fixed_t maxfrac);

// ---- blockmap iteration (ch 05 §2), also used by the arch-vile search (06 §6.6) ----
int P_BlockLinesIterator(int x, int y, int (*func)(int32_t line));
int P_BlockThingsIterator(int x, int y, int (*func)(int32_t mo));
int32_t P_BlockmapEntry(int32_t index);   // signed 16-bit entry of the BLOCKMAP lump (03 §2.10)
void P_MakeDivline(int32_t line, divline_t *dl);
int  P_ThingHeightClip(int32_t thing);    // 05 §12 steps 1..3 (returns 1 if it fits)

// ---- written by the crossing overflow of 05 §14.2 (143rd crossing) ----
// REGISTER defined in p_maputl.c: the slope found by a player's last gun aim (07 §3.1).
// p_pspr.c should store its aim result here and read it for every pellet of the shot.
extern fixed_t bulletslope;

// ---- reject table with the short-table rule (03 §2.9, 13 #22) ----
int P_RejectByte(int32_t byteindex);
