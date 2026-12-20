// sectors.h -- extra shared declarations of this area (see README.md). GPLv2.
// Area "sectors" = chapter 08: p_spec.c p_doors.c p_floor.c p_ceilng.c p_plats.c
// p_lights.c p_switch.c p_telept.c
#pragma once
// included from game.h; do not include game.h here except for types

// ---------------- line flags (ch 03 §2.2 / ch 08 §0.1) ----------------
#ifndef ML_TWOSIDED
#define ML_TWOSIDED 4
#endif
#ifndef ML_SECRET
#define ML_SECRET 32
#endif

// ---------------- returning-switch places: BUTTONS_BASE, 16 x 8 words (ch 08 §10) ----------------
#define MAXBUTTONS   16
#define BUTTON_SIZE  8
#define BT_LINE      0     // line ptr
#define BT_WHERE     1     // wall part: 0 top, 1 middle, 2 bottom
#define BT_TEXTURE   2     // texture number to restore
#define BT_TIMER     3     // remaining tics; 0 = place free
#define BT_SOUNDORG  4     // sector ptr (front sector of the line), 0 when free
#define BUTTONTIME   35
enum { BW_TOP = 0, BW_MIDDLE = 1, BW_BOTTOM = 2 };
// SOUND ORIGIN CONTRACT (for s_sound.c, ch 08 §10 / ch 11 §1 / decision #29):
//  * pressing a switch calls S_StartSound(G(BUTTONS_BASE, BT_SOUNDORG), SFX_SWTCHN): a sector
//    ptr (sector sound) or 0 (nowhere).
//  * a switch returning calls S_StartSound(BUTTONS_BASE + i*BUTTON_SIZE, SFX_SWTCHN).  An origin in
//    [BUTTONS_BASE, BUTTONS_BASE + MAXBUTTONS*BUTTON_SIZE) is "switch timer i", a source of its own,
//    whose position is (x = P_ButtonSoundX(origin), y = 0), re-read live while it plays.
static inline int P_IsButtonOrigin(int32_t origin) {
    return origin >= BUTTONS_BASE && origin < BUTTONS_BASE + MAXBUTTONS * BUTTON_SIZE; }
static inline int32_t P_ButtonSoundX(int32_t origin) {   // raw x: remaining time of the next place, 0 for the last
    return (origin + BUTTON_SIZE < BUTTONS_BASE + MAXBUTTONS * BUTTON_SIZE) ? (int32_t)M[origin + BUTTON_SIZE + BT_TIMER] : 0; }

// ---------------- mover types (numbers of ch 08) ----------------
enum { DOOR_NORMAL = 0, DOOR_CLOSE30_OPEN = 1, DOOR_CLOSE = 2, DOOR_OPEN = 3, DOOR_RAISE_IN_5MIN = 4,
       DOOR_BLAZE_RAISE = 5, DOOR_BLAZE_OPEN = 6, DOOR_BLAZE_CLOSE = 7 };                 // §5.2
enum { FLOOR_LOWER = 0, FLOOR_LOWER_TO_LOWEST = 1, FLOOR_TURBO_LOWER = 2, FLOOR_RAISE = 3,
       FLOOR_RAISE_TO_NEAREST = 4, FLOOR_RAISE_TO_TEXTURE = 5, FLOOR_LOWER_AND_CHANGE = 6,
       FLOOR_RAISE_24 = 7, FLOOR_RAISE_24_CHANGE = 8, FLOOR_RAISE_CRUSH = 9, FLOOR_RAISE_TURBO = 10,
       FLOOR_DONUT_RAISE = 11, FLOOR_RAISE_512 = 12 };                                     // §6.2
enum { CEIL_LOWER_TO_FLOOR = 0, CEIL_RAISE_TO_HIGHEST = 1, CEIL_LOWER_AND_CRUSH = 2,
       CEIL_CRUSH_AND_RAISE = 3, CEIL_FAST_CRUSH_AND_RAISE = 4, CEIL_SILENT_CRUSH_AND_RAISE = 5 }; // §7.1
enum { PLAT_PERPETUAL = 0, PLAT_DOWN_WAIT_UP = 1, PLAT_RAISE_AND_CHANGE = 2,
       PLAT_RAISE_NEAREST_CHANGE = 3, PLAT_BLAZE_DWU = 4 };                                // §8.1
enum { PS_UP = 0, PS_DOWN = 1, PS_WAITING = 2, PS_IN_STASIS = 3 };                       // §8.1 phases
enum { MP_OK = 0, MP_CRUSHED = 1, MP_PASTDEST = 2 };                                      // §5.1 results
enum { BUILD8 = 0, TURBO16 = 1 };                                                         // §6.3

// ---------------- boss deaths (ch 06 §7.1) ----------------
// EV_DoFloor(line,type) / EV_DoDoor(line,type) read only LN_TAG of the line for these types, so a
// fake line record with only LN_TAG set works.  Simpler: call the tag versions (no line needed):
//   floors 666 sink:       EV_DoFloorTag(666, FLOOR_LOWER_TO_LOWEST)
//   MAP07 arachnotron:     EV_DoFloorTag(667, FLOOR_RAISE_TO_TEXTURE)
//   E4M6 cyberdemon:       EV_DoDoorTag(666, DOOR_BLAZE_OPEN)
//   Commander Keen:        EV_DoDoorTag(666, DOOR_OPEN)
// (FLOOR_RAISE_24_CHANGE is the only floor type that needs a real line: its front sector.)
int  EV_DoFloorTag(int tag, int floortype);
int  EV_DoDoorTag(int tag, int doortype);

// ---------------- registers of this area (defined in p_spec.c) ----------------
extern int timelimit;        // deathmatch time limit in minutes (-timer / -avg), set by the flow (01 §5.2)
extern int levelTimer;       // 1 = the level timer runs (08 §12 step 1)
extern int levelTimeCount;   // remaining tics of the level timer
extern int numanims;         // entries in ANIMDEF_BASE (boot)
extern int numswitches;      // pairs in SWITCHTEX_BASE (boot)
// numscrolls (game.h) is defined in p_spec.c too.

// ---------------- internal to the sector files ----------------
// p_spec.c: new mover = TH_Alloc + kind + P_AddThinker + MV_SECTOR (order of creation, 00 §5)
int32_t P_NewMover(int kind, int32_t sec);
// p_spec.c: neighbor helpers (§0.2)
int32_t getNextSector(int32_t line, int32_t sec);
int32_t P_SectorLine(int32_t sec, int i);                 // i-th entry of the sector's line list
int     P_FindSectorFromTag(int tag, int start);          // next sector index > start with tag, or -1
fixed_t P_FindLowestFloorSurrounding(int32_t sec);
fixed_t P_FindHighestFloorSurrounding(int32_t sec);
fixed_t P_FindNextHighestFloor(int32_t sec, fixed_t currentheight);
fixed_t P_FindLowestCeilingSurrounding(int32_t sec);
fixed_t P_FindHighestCeilingSurrounding(int32_t sec);
int     P_FindMinSurroundingLight(int32_t sec, int max);
// p_floor.c
int  T_MovePlane(int32_t sector, fixed_t speed, fixed_t dest, int crush, int floorOrCeiling, int direction);
void T_MoveFloor(int32_t fl);
int  EV_BuildStairs(int32_t line, int type);
int  EV_DoDonut(int32_t line);
// p_doors.c
void T_VerticalDoor(int32_t door);
int  EV_DoLockedDoor(int32_t line, int doortype, int32_t thing);
void EV_VerticalDoor(int32_t line, int32_t thing);
void P_SpawnDoorCloseIn30(int32_t sec);
void P_SpawnDoorRaiseIn5Mins(int32_t sec);
// p_ceilng.c
void T_MoveCeiling(int32_t c);
int  EV_DoCeiling(int32_t line, int type);
int  EV_CeilingCrushStop(int32_t line);
void P_ClearActiveCeilings(void);
// p_plats.c
void T_PlatRaise(int32_t plat);
int  EV_DoPlat(int32_t line, int type, int amount);
void EV_StopPlat(int32_t line);
void P_ClearActivePlats(void);
// p_lights.c
void T_LightFlash(int32_t f);
void T_StrobeFlash(int32_t f);
void T_FireFlicker(int32_t f);
void T_Glow(int32_t g);
void P_SpawnLightFlash(int32_t sec);
void P_SpawnStrobeFlash(int32_t sec, int darktime, int inSync);
void P_SpawnFireFlicker(int32_t sec);
void P_SpawnGlowingLight(int32_t sec);
int  EV_StartLightStrobing(int32_t line);
int  EV_TurnTagLightsOff(int32_t line);
int  EV_LightTurnOn(int32_t line, int bright);
// p_switch.c
void P_ChangeSwitchTexture(int32_t line, int useAgain);
void P_ClearButtons(void);
void P_UpdateButtons(void);
// p_telept.c
int  EV_Teleport(int32_t line, int side, int32_t thing);
