// flow.h -- extra shared declarations of this area (see README.md). GPLv2.
// Area "flow": g_game.c, dehacked.c, s_sound.c, st_stuff.c, main.c (ch 01, 10 §1-2/§5-7, 11, 12, 15, 16).
#pragma once
// included from game.h; do not include game.h here except for types
#include <stdint.h>

// ---------------- g_game.c ----------------
extern int gamemode_edition;     // 16 §16.2.2: EDITION_*
enum { EDITION_SHAREWARE = 0, EDITION_REGISTERED = 1, EDITION_RETAIL = 2, EDITION_COMMERCIAL = 3 };
extern int netdemo;              // 12 §3.1 step 3: network game because player 1 is in the recording
extern int singledemo;           // started with -playdemo: the program ends with the recording (12 §3.3)
extern int advancedemo;          // 01 §7: title loop wants its next step at the start of the next tic
extern int quit_requested;       // set when the program must end (end of -playdemo); G_Ticker returns at once
extern int demo_lump;            // lump of the recording that plays (-1 none)
extern int wipegamestate;        // 10 §0.4 step 2 / §7: kind of screen of the last picture (-1 = force a melt)
extern int page_lump;            // 01 §7: title page lump shown in GS_DEMOSCREEN
extern int automapactive;        // automap not modelled (always 0 here); TODO(flow): automap
extern int wminfo_partime, wminfo_maxfrags;   // 03 §3 step 1, 01 §6.5
extern int bodyqueslot;          // 04 §7.2 body queue (32 entries); reset by G_DoLoadLevel (03 §3 step 6)
extern int g_loading_level;      // 1 while P_SetupLevel runs (04 §7.3 "while the level is being loaded")

// Player start / deathmatch start records (PSTARTS_BASE/DMSTARTS_BASE, 8 words ST_*) hold the RAW map
// values (x, y in whole units, angle in degrees as in the THINGS lump), like the THINGS entry.
int  G_CheckSpot(int playernum, int32_t mthing);  // 04 §7.2 "testing a start" / §7.3 (player without body)
void G_DeathMatchSpawnPlayer(int playernum);      // 04 §7.3 -- P_SetupLevel calls it in deathmatch (03 §3 step 8)
                                                  //   after setting P_MO of every player to 0
void G_DeferedInitNew(int skill, int episode, int map);   // 01 §4.3 (menu / idclev); pending change
void G_PlayerFinishLevel(int p);                  // 01 §6.2 step 1
void G_WorldDone(void);                           // 01 §6.4, called by the intermission when it ends
void D_AdvanceDemo(void);                         // 01 §7: next title step at the start of the next tic
void D_DoAdvanceDemo(void);
void D_Display(void);                             // per picture: melt display draws (10 §7), no pixels
int  G_LevelRuns(void);
extern const char *quit_reason;                   // harness only
extern int levels_completed;                      // harness only                           // 01 §3.1 "the level" steps 1-2: 1 if P_Ticker runs

// intermission (10 §5) and finale (10 §6) state, read by the renderer
extern int wi_state, wi_spstate, wi_cntpause, wi_accelerate, wi_pointeron, wi_dofrags;
extern int wi_cnt_kills[4], wi_cnt_items[4], wi_cnt_secret[4], wi_cnt_frags[4], wi_cnt_time, wi_cnt_par, wi_cnt;
extern int wi_dm_frags[4][4], wi_dm_totals[4];
extern int wi_epsd, wi_anim_ctr[10], wi_anim_next[10];
extern int wi_plyr_in[4], wi_plyr_kills[4], wi_plyr_items[4], wi_plyr_secret[4], wi_plyr_time[4], wi_plyr_frags[4][4];
extern int wminfo_maxkills, wminfo_maxitems, wminfo_maxsecret, wminfo_pnum;
enum { WI_STATCOUNT = 0, WI_SHOWNEXTLOC = 1, WI_NOSTATE = 2 };
extern int finalestage, finale_text, finale_flatidx;   // finale_text = TXT_* offset; flat index into the BGFLAT table
void F_FlatName(uint32_t *n0, uint32_t *n1);   // flat (or cast picture) behind the finale
extern int castnum, casttics, caststate, castdeath, castframes, castonmelee, castattacking;

// ---------------- dehacked.c (ch 15) ----------------
const uint8_t *D_Text(int txt);   // text bytes (0-terminated) of TXT_* offset, patched or English
int  D_TextLen(int txt);
extern uint32_t deh_bgflat[11][2];  // 15 §4: BGFLATE1..4, BGFLAT06,11,20,30,15,31, BGCASTCALL (0,0 = not patched)
enum { BG_E1 = 0, BG_E2, BG_E3, BG_E4, BG_06, BG_11, BG_20, BG_30, BG_15, BG_31, BG_CAST };
extern uint8_t cheatseq[17][16];    // 15 §5 cheat key sequences (0-terminated), order of CHEAT_*
enum { CHEAT_MUS = 0, CHEAT_CHOPPERS, CHEAT_GOD, CHEAT_AMMO, CHEAT_AMMONOKEY, CHEAT_NOCLIP1, CHEAT_NOCLIP2,
       CHEAT_BEHOLDV, CHEAT_BEHOLDS, CHEAT_BEHOLDI, CHEAT_BEHOLDR, CHEAT_BEHOLDA, CHEAT_BEHOLDL,
       CHEAT_BEHOLD, CHEAT_CLEV, CHEAT_MYPOS, CHEAT_MAP };

// ---------------- s_sound.c (ch 11) ----------------
// Sound origins: a mobj (pool address), a sector (SECP(i), its center SEC_SOUNDX/Y), a switch timer
// place BUTTONS_BASE + 8*k (08 §10 "positions of the sounds"), or 0 = nowhere.
#define NUMCHANNELS 8                  // snd_channels default (01 §8.2)
extern int32_t chan_origin[NUMCHANNELS], chan_sfx[NUMCHANNELS], chan_vol[NUMCHANNELS], chan_sep[NUMCHANNELS],
               chan_pitch[NUMCHANNELS], chan_endtic[NUMCHANNELS];   // chan_sfx 0 = free
extern int snd_SfxVolume;              // 0..127, setting x 8 (11 §1), 64 at first
extern int mus_playing, mus_looping, mus_paused;
void S_Start(void);                    // 03 §3 step 3: stop all sounds, level music (11 §5.2)
void S_StopChannel(int cnum);
void S_PauseSound(void);
void S_ResumeSound(void);

// ---------------- st_stuff.c (ch 10 §1-2) ----------------
extern int st_faceindex, st_facecount, st_priority, st_lastattackdown, st_oldhealth, st_randomnumber;
extern int st_oldweaponsowned[9], st_keyboxes[3], st_fragscount;
// face index = pain level * 8 + offset (0..2 straight, 3 turned A "stftr", 4 turned B "stftl", 5 ouch,
// 6 grin, 7 rage); 40 = god, 41 = dead
extern int showMessages, message_on, message_counter, message_nottobeheard, message_dontfuckwithme;
extern int hu_msg_txt, hu_msg_arg;     // shown message: TXT_* offset (+ argument), -1 none
void HU_Start(void);                   // 10 §2.1 at body creation (ST_Start calls it too)
