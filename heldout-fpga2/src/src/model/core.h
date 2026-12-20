// core.h -- C reference model (testbench only, NOT part of the circuit).
// Hardware-shaped: all game state lives in the word-addressed external memory M[]
// with the layout of ../rtl/layout.vh, exactly as the RTL keeps it, so that the two
// can be compared word by word after every tic.  GPLv2.
#pragma once
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "layout_c.h"   // generated from ../rtl/layout.vh by the Makefile (sed)
#include "defs_c.h"     // generated from ../gen/defs.vh

typedef int32_t fixed_t;
typedef uint32_t angle_t;
#define FRACBITS 16
#define FRACUNIT 65536
#define ANG45  0x20000000u
#define ANG90  0x40000000u
#define ANG180 0x80000000u
#define ANG270 0xC0000000u
#define ANGLETOFINESHIFT 19
#define FINEMASK 8191
#define MAXINT ((int32_t)0x7fffffff)
#define MININT ((int32_t)0x80000000)

// ---------------- external memory ----------------
extern uint32_t *M;                                   // XM_WORDS words
static inline int32_t RD(int32_t a) { return (int32_t)M[a]; }
static inline void WR(int32_t a, int32_t v) { M[a] = (uint32_t)v; }
static inline uint8_t RB(uint32_t ba) { return (M[ba >> 2] >> ((ba & 3) * 8)) & 0xff; }   // byte read
static inline void WB(uint32_t ba, uint8_t v) {
    uint32_t s = (ba & 3) * 8; M[ba >> 2] = (M[ba >> 2] & ~(0xffu << s)) | ((uint32_t)v << s); }
static inline int32_t RS16(uint32_t ba) { return (int16_t)(RB(ba) | (RB(ba + 1) << 8)); }
static inline int32_t RU16(uint32_t ba) { return RB(ba) | (RB(ba + 1) << 8); }
static inline int32_t R32(uint32_t ba) { return (int32_t)(RB(ba) | (RB(ba+1) << 8) | (RB(ba+2) << 16) | ((uint32_t)RB(ba+3) << 24)); }
// record address helpers
#define SECP(i)  (SECTORS_BASE + ((i) << SEC_SHIFT))
#define LINEP(i) (LINES_BASE + ((i) << LINE_SHIFT))
#define SIDEP(i) (SIDES_BASE + ((i) << SIDE_SHIFT))
#define SEGP(i)  (SEGS_BASE + ((i) << SEG_SHIFT))
#define SSECP(i) (SSECS_BASE + ((i) << SSEC_SHIFT))
#define NODEP(i) (NODES_BASE + ((i) << NODE_SHIFT))
#define PLAYERP(i) (PLAYERS_BASE + (i) * PLAYER_SIZE)
#define F(p, fld) M[(p) + (fld)]                         /* raw field access (uint32) */
#define G(p, fld) ((int32_t)M[(p) + (fld)])              /* signed field read */
#define S(p, fld, v) (M[(p) + (fld)] = (uint32_t)(int32_t)(v))  /* field write */

// ---------------- internal ROM/RAM tables (BRAM in the circuit) ----------------
extern int32_t trig[14336];          // tangent[0..4095] followed by sine[0..10239]
#define finetangent(i) trig[(i)]
#define finesine(i)    trig[4096 + (i)]
#define finecosine(i)  trig[4096 + 2048 + (i)]
extern int32_t tantoangle[2049];
extern uint8_t rndtable[256];
extern int32_t states[NUMSTATES][8];  // sprite, frame(|0x8000 bright), tics, action, next, misc1, misc2
#define ST_SPRITE 0
#define ST_FRAME  1
#define ST_TICS   2
#define ST_ACTION 3
#define ST_NEXT   4
#define ST_MISC1  5
#define ST_MISC2  6
extern int32_t mobjinfo[NUMMOBJTYPES][32];   // MI_* fields
extern int32_t weaponinfo[9][8];             // ammo, up, down, ready, atk, flash
#define WI_AMMO 0
#define WI_UP 1
#define WI_DOWN 2
#define WI_READY 3
#define WI_ATK 4
#define WI_FLASH 5
extern uint32_t sprnames[NUMSPRITES];
extern int32_t sfxinfo[NUMSFX][8];           // name0,name1,priority,link,pitch,volume
extern uint32_t musicnames[NUMMUSIC][2];
extern uint32_t switchnames[NUMSWITCHES][8]; // off0,off1,on0,on1,game
extern int32_t animdefs[NUMANIMS][8];        // istexture, speed, first0, first1, last0, last1
extern uint8_t textrom[TEXTS_BYTES];
extern uint8_t gammatab[5][256];

// ---------------- math (chapter 02) ----------------
int32_t FixedMul(int32_t a, int32_t b);
int32_t FixedDiv(int32_t a, int32_t b);
angle_t R_PointToAngle2(fixed_t x1, fixed_t y1, fixed_t x2, fixed_t y2);
fixed_t P_AproxDistance(fixed_t dx, fixed_t dy);
int P_Random(void);                 // game sequence
int M_Random(void);                 // display sequence
void M_ClearRandom(void);
extern int prndindex, rndindex;

// ---------------- WAD ----------------
extern int32_t numlumps;
extern uint32_t wad_dir;            // byte address of directory
int  W_CheckNumForName(uint32_t n0, uint32_t n1);  // name as 2 LE words, upper-cased compare; -1 if missing
int  W_GetNumForName(uint32_t n0, uint32_t n1);    // fatal if missing
uint32_t W_LumpPos(int lump);       // byte address of lump data
int32_t  W_LumpLen(int lump);
void W_LumpName(int lump, uint32_t *n0, uint32_t *n1);   // upper-cased
void name8(const char *s, uint32_t *n0, uint32_t *n1);    // C string -> 2 words, upper-cased
void name8_at(uint32_t ba, uint32_t *n0, uint32_t *n1);   // 8 name bytes at byte address -> words, upper-cased, cut at 0
uint32_t upcase_word(uint32_t w);

// ---------------- thinker pool ----------------
int32_t  TH_Alloc(void);            // returns a zeroed slot (word address), not linked
void     P_AddThinker(int32_t th);  // link at the tail of the thinker list
void     P_RemoveThinker(int32_t th);   // mark TK_REMOVED; unlinked by P_RunThinkers
void     P_InitThinkers(void);      // empty list, reset allocator

void I_Error(const char *fmt, ...) __attribute__((noreturn));
extern int trace_level;
