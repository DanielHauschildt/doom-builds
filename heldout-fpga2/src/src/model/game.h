// game.h -- globals ("registers" in the circuit) and the function contract of the C
// reference model.  Names follow the structure of the original engine; behavior follows
// the spec (~/spec/spec).  Every function lists the spec section it implements.  GPLv2.
#pragma once
#include "core.h"

// ======================= game setup / flow (ch 01, 12, 16) =======================
extern int is_doom2;          // edition: Doom II (freedoom2) vs Doom 1
extern int is_ultimate;       // version rules: 1 = Ultimate Doom (freedoom1), 0 = 1.9 (freedoom2)
extern int gameskill, gameepisode, gamemap;
extern int netgame, deathmatch, respawnparm, respawnmonsters, fastparm, nomonsters;
extern int consoleplayer, displayplayer;
extern int gametic, leveltime;
extern int totalkills, totalitems, totalsecret;
extern int paused, menuactive, usergame, viewactive;
extern int gamestate;         // GS_LEVEL, GS_INTERMISSION, GS_FINALE, GS_DEMOSCREEN
enum { GS_LEVEL = 0, GS_INTERMISSION = 1, GS_FINALE = 2, GS_DEMOSCREEN = 3 };
extern int gameaction;        // pending change
enum { GA_NOTHING = 0, GA_LOADLEVEL, GA_NEWGAME, GA_LOADGAME, GA_SAVEGAME, GA_PLAYDEMO,
       GA_COMPLETED, GA_VICTORY, GA_WORLDDONE, GA_SCREENSHOT };
extern int demoplayback;
extern uint32_t demo_p, demo_end;   // byte addresses into XM (recording lump)
extern int secretexit, wminfo_next, wminfo_last, wminfo_didsecret;
extern int sky_texture;             // texture number of the sky (chapter 01 §4.1)
extern int skyflatnum;
extern int nextmap_unchanged;       // "unchanged" next map of 01 §6.3
extern int lastnext_map;
extern int brain_switch;            // Icon spitter switch, never reset (06 §8)
extern int intermission_tics, finale_tics;

// ======================= map (ch 03) =======================
extern int numvertexes, numsegs, numsectors, numsubsectors, numnodes, numlines, numsides;
extern int32_t bmaporgx, bmaporgy, bmapwidth, bmapheight;   // may be changed by overflow 05 §14.2
extern uint32_t blockmap_ba;      // byte address of BLOCKMAP lump data (offsets in 16-bit units from here)
extern int32_t blockmap_len;
extern uint32_t reject_ba; extern int32_t reject_len;
extern int32_t linelist_total;    // total entries of all sector line lists (03 §2.9 overflow value)
extern int numdmstarts;
extern int iquehead, iquetail;
extern int numbrainspots, brainspot_cur;
extern int numscrolls;
extern int levelstarttic;

// ======================= movement results (ch 05 §0.2) =======================
extern int32_t tmthing, tmflags, tmx, tmy;
extern fixed_t tmbbox[4];          // BOXTOP, BOXBOTTOM, BOXLEFT, BOXRIGHT
enum { BOXTOP = 0, BOXBOTTOM = 1, BOXLEFT = 2, BOXRIGHT = 3 };
extern fixed_t tmfloorz, tmceilingz, tmdropoff;
extern int32_t ceilingline;        // line ptr or 0
extern int numspechit;             // count of touched lines (may be -1)
extern int floatok;                // "would fit"
extern int crushchange, nofit;
extern fixed_t opentop, openbottom, openrange, lowfloor;
extern fixed_t attackrange;        // last shot range
extern int32_t linetarget;         // last aimed object
extern int32_t validcount;
extern int onground;               // "player on ground" (04 §9.4)

// ======================= core helpers (core.c) =======================
void core_init(const char *gendir, const char *wadfile);

// ======================= render data (r_data.c, ch 03 §4, ch 08 §11) =======================
void R_InitData(void);             // textures (composites into COMPOSITE_BASE), flats, sprites; at boot
int  R_TextureNumForName(uint32_t ba);       // 8-byte name at byte addr; '-' => 0; unknown => fatal
int  R_CheckTextureNumForName(uint32_t n0, uint32_t n1);   // -1 if missing
int  R_FlatNumForName(uint32_t ba);          // fatal if unknown (03 §4.4)
int  R_CheckFlatNumForName(uint32_t n0, uint32_t n1);       // -1 if no lump
int32_t R_TextureHeight(int tex);            // fixed point
extern int numtextures, firstflat, numflats, firstspritelump, numspritelumps;

// ======================= level setup (p_setup.c, ch 03) =======================
void P_SetupLevel(int episode, int map);     // 03 §3 steps 4..10 (the caller does 1..3)
int32_t R_PointInSubsector(fixed_t x, fixed_t y);   // subsector ptr (05 §1.3)
void P_SpawnMapThing(int32_t mt);            // 04 §5.2; mt = ptr to an 8-word ST_* record

// ======================= objects (p_mobj.c, p_tick.c, ch 04) =======================
int32_t P_SpawnMobj(fixed_t x, fixed_t y, fixed_t z, int type);   // z may be ONFLOORZ/ONCEILINGZ
#define ONFLOORZ   MININT
#define ONCEILINGZ MAXINT
void P_RemoveMobj(int32_t mo);
int  P_SetMobjState(int32_t mo, int state);  // returns 0 if the object was removed
void P_MobjThinker(int32_t mo);
void P_SpawnPuff(fixed_t x, fixed_t y, fixed_t z);
void P_SpawnBlood(fixed_t x, fixed_t y, fixed_t z, int damage);
void P_CheckMissileSpawn(int32_t th);
int32_t P_SpawnMissile(int32_t source, int32_t dest, int type);
void P_SpawnPlayerMissile(int32_t source, int type);
void P_ExplodeMissile(int32_t mo);
void P_SpawnPlayer(int32_t mt);              // 04 §7.1
void P_RespawnSpecials(void);                // 04 §8.2
void P_Ticker(void);                         // 01 §3.1 "the level" steps 3..7 / 04 §1.1
void P_RunThinkers(void);
void P_CallAction(int action, int32_t mo);   // dispatch of an object action (p_enemy.c)

// ======================= map utilities (p_maputl.c, p_map.c, p_sight.c, ch 05) =======================
typedef struct { fixed_t x, y, dx, dy; } divline_t;
int  P_PointOnLineSide(fixed_t x, fixed_t y, int32_t line);          // 05 §1.1
int  P_PointOnDivlineSide(fixed_t x, fixed_t y, divline_t *dl);       // 05 §1.2
int  P_BoxOnLineSide(fixed_t *box, int32_t line);
fixed_t P_InterceptVector(divline_t *v2, divline_t *v1);              // 05 §1.4
void P_LineOpening(int32_t line);                                     // 05 §1.5
void P_UnsetThingPosition(int32_t mo);
void P_SetThingPosition(int32_t mo);
int  P_CheckPosition(int32_t mo, fixed_t x, fixed_t y);               // 05 §3
int  P_TryMove(int32_t mo, fixed_t x, fixed_t y);                     // 05 §4
int  P_TeleportMove(int32_t mo, fixed_t x, fixed_t y);                // 05 §5
void P_SlideMove(int32_t mo);                                         // 05 §6
fixed_t P_AimLineAttack(int32_t t1, angle_t angle, fixed_t distance); // 05 §8
void P_LineAttack(int32_t t1, angle_t angle, fixed_t distance, fixed_t slope, int damage);  // 05 §9
void P_UseLines(int32_t player);                                      // 05 §10
void P_RadiusAttack(int32_t spot, int32_t source, int damage);        // 05 §11
int  P_ChangeSector(int32_t sector, int crunch);                      // 05 §12, returns nofit
int  P_CheckSight(int32_t t1, int32_t t2);                            // 05 §13

// ======================= monsters (p_enemy.c, ch 06) =======================
void P_NoiseAlert(int32_t target, int32_t emitter);                   // 06 §1
// all object actions are reached through P_CallAction

// ======================= weapons / items / damage (p_pspr.c, p_inter.c, ch 07) =======================
void P_SetupPsprites(int32_t player);                                 // 07 §1.3
void P_MovePsprites(int32_t player);                                  // 07 §1.2
void P_SetPsprite(int32_t player, int position, int state);           // 07 §1.1
void P_DropWeapon(int32_t player);
void P_CallPspAction(int action, int32_t player, int position);       // weapon action dispatch
void P_TouchSpecialThing(int32_t special, int32_t toucher);           // 07 §5
void P_DamageMobj(int32_t target, int32_t inflictor, int32_t source, int damage);  // 07 §6
void P_KillMobj(int32_t source, int32_t target);                      // 07 §7
int  P_GivePower(int32_t player, int power);

// ======================= player (p_user.c, ch 04 §9) =======================
void P_PlayerThink(int32_t player);

// ======================= sectors (p_spec.c etc., ch 08) =======================
void P_InitPicAnims(void);                   // boot: ANIMDEF table (08 §11.1)
void P_InitSwitchList(void);                 // boot: SWITCHTEX table (08 §10)
void P_SpawnSpecials(void);                  // 08 §12
void P_UpdateSpecials(void);                 // 08 §1 step 3 (timer, animations, scrolls, buttons)
void P_CrossSpecialLine(int32_t line, int side, int32_t thing);
void P_ShootSpecialLine(int32_t thing, int32_t line);
int  P_UseSpecialLine(int32_t thing, int32_t line, int side);
void P_PlayerInSpecialSector(int32_t player);
void T_RunMover(int32_t th);                 // one mover's turn, dispatch on TH_KIND
int  EV_DoFloor(int32_t line, int floortype);
int  EV_DoDoor(int32_t line, int doortype);
// (other EV_* are internal to the sector files)

// ======================= game flow (g_game.c, ch 01, 12) =======================
void G_Ticker(void);                         // one tic, 01 §3.1 steps 2..8 (commands come from demo or input)
void G_InitNew(int skill, int episode, int map);   // 01 §4.1
void G_DoLoadLevel(void);                    // 01 §4.2
void G_PlayerReborn(int p);                  // 04 §7.4 starting values
void G_DeferedPlayDemo(int demonum);         // DEMOn lump
void G_ExitLevel(void);
void G_SecretExitLevel(void);
void D_StartTitle(void);
extern int demosequence, pagetic;
extern int input_cmd[4];                     // local input command for this tic (fwd,side,turn,buttons) - harness sim

// ======================= dehacked (dehacked.c, ch 15) =======================
void D_ApplyDehacked(void);

// ======================= sound hooks (s_sound.c, ch 11) =======================
// Sound never changes the game, but starting a sound makes display draws (11 §3).
void S_StartSound(int32_t origin, int sfx);  // origin = mobj ptr, sector ptr (its center), or 0 = no position
void S_StopSound(int32_t origin);
void S_StartMusic(int music, int looping);
void S_UpdateSounds(int32_t listener);

// ======================= status bar ticker (st_stuff.c, ch 10 §1) =======================
void ST_Ticker(void);                        // face logic etc. (display draws)
void ST_Start(void);
void HU_Ticker(void);
void P_SetMessage(int32_t player, int txt);  // txt = TXT_* offset

// ======================= per-area extra declarations =======================
#include "world.h"    // p_setup, p_mobj, p_tick, p_maputl, p_map, p_sight
#include "sectors.h"  // ch 08 files
#include "actors.h"   // p_enemy, p_pspr, p_inter, p_user
#include "flow.h"     // g_game, dehacked, s_sound, st_stuff, main
#include "render.h"   // r_data, renderer
