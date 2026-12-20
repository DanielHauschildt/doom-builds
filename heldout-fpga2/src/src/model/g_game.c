// g_game.c -- game flow: the tic (01 §3), starting games and levels (01 §4), lives (01 §5, 04 §7),
// level completion (01 §6), intermission tic logic (10 §5), finale tic logic (10 §6), screen melt
// draws (10 §7), title loop (01 §7), playback of recordings (12 §1, §3).  GPLv2.
//
// REGISTERS (besides the "game setup / flow" block of game.h, which this file defines):
//   gamemode_edition, netdemo, singledemo, advancedemo, quit_requested, demo_lump, wipegamestate, page_lump,
//   automapactive, wminfo_partime, wminfo_maxfrags, wminfo_maxkills, wminfo_maxitems, wminfo_maxsecret,
//   wminfo_pnum, bodyqueslot, bodyque[32] (TODO(flow): integrator may move it into an XM region),
//   g_loading_level, savegameslot, d_skill, d_episode, d_map (pending new game),
//   intermission: wi_state, wi_spstate, wi_cntpause, wi_accelerate, wi_pointeron, wi_dofrags, wi_cnt,
//     wi_cnt_kills[4], wi_cnt_items[4], wi_cnt_secret[4], wi_cnt_frags[4], wi_cnt_time, wi_cnt_par,
//     wi_dm_frags[4][4], wi_dm_totals[4], wi_epsd, wi_anim_ctr[10], wi_anim_next[10],
//     wi_plyr_in/kills/items/secret/time[4], wi_plyr_frags[4][4]
//   finale: finalestage, finale_text, finale_flatidx, castnum, casttics, caststate, castdeath, castframes,
//     castonmelee, castattacking
// Harness only (not circuit): quit_reason, levels_completed.
#include "game.h"

// ---------------- game.h "game setup / flow" registers ----------------
int is_doom2, is_ultimate;
int gameskill, gameepisode, gamemap;
int netgame, deathmatch, respawnparm, respawnmonsters, fastparm, nomonsters;
int consoleplayer, displayplayer;
int gametic, leveltime;
int totalkills, totalitems, totalsecret;
int paused, menuactive, usergame, viewactive;
int gamestate = GS_DEMOSCREEN;
int gameaction = GA_NOTHING;
int demoplayback;
uint32_t demo_p, demo_end;
int secretexit, wminfo_next, wminfo_last, wminfo_didsecret;   // wminfo_next/last are 0-based map numbers
int sky_texture, skyflatnum;
int nextmap_unchanged, lastnext_map;     // kept for compatibility: lastnext_map = wminfo_next + 1
int brain_switch;
int intermission_tics, finale_tics;      // intermission clock (bcnt), finale clock (finalecount)
int demosequence, pagetic;
int input_cmd[4];

// ---------------- flow.h registers ----------------
int gamemode_edition = EDITION_COMMERCIAL;
int netdemo, singledemo, advancedemo, quit_requested, demo_lump = -1;
int wipegamestate = GS_DEMOSCREEN;       // 10 §0.4 step 2: at the start the kind counts as title page
int page_lump = -1, automapactive;
int wminfo_partime, wminfo_maxfrags, wminfo_maxkills, wminfo_maxitems, wminfo_maxsecret, wminfo_pnum;
int bodyqueslot, g_loading_level;
static int32_t bodyque[32];
static int savegameslot, d_skill, d_episode, d_map, demo_pending;

int wi_state, wi_spstate, wi_cntpause, wi_accelerate, wi_pointeron, wi_dofrags, wi_cnt;
int wi_cnt_kills[4], wi_cnt_items[4], wi_cnt_secret[4], wi_cnt_frags[4], wi_cnt_time, wi_cnt_par;
int wi_dm_frags[4][4], wi_dm_totals[4];
int wi_epsd, wi_anim_ctr[10], wi_anim_next[10];
int wi_plyr_in[4], wi_plyr_kills[4], wi_plyr_items[4], wi_plyr_secret[4], wi_plyr_time[4], wi_plyr_frags[4][4];
int finalestage, finale_text, finale_flatidx;
int castnum, casttics, caststate, castdeath, castframes, castonmelee, castattacking;

const char *quit_reason = "tic limit";
int levels_completed;


#define TICRATE 35
#define PL(i) PLAYERP(i)
static int ingame(int i) { return G(PL(i), P_INGAME) != 0; }
static fixed_t map_to_fixed(int32_t v) { return (int32_t)((uint32_t)v << FRACBITS); }

// =====================================================================================
// 04 §7.4 starting values
// =====================================================================================
void G_PlayerReborn(int p) {
    int32_t pl = PL(p);
    int32_t frags[4], kc = G(pl, P_KILLCOUNT), ic = G(pl, P_ITEMCOUNT), sc = G(pl, P_SECRETCOUNT);
    int32_t in = G(pl, P_INGAME), idx = G(pl, P_INDEX), turbo = G(pl, P_TURBOMARK);
    for (int i = 0; i < 4; i++) frags[i] = G(pl, P_FRAGS + i);
    memset(&M[pl], 0, PLAYER_SIZE * 4);                    // everything else becomes 0 or none
    for (int i = 0; i < 4; i++) S(pl, P_FRAGS + i, frags[i]);   // frags, kills, items, secrets stay
    S(pl, P_KILLCOUNT, kc); S(pl, P_ITEMCOUNT, ic); S(pl, P_SECRETCOUNT, sc);
    S(pl, P_INGAME, in); S(pl, P_INDEX, idx); S(pl, P_TURBOMARK, turbo);   // bookkeeping, not player values
    S(pl, P_USEDOWN, 1); S(pl, P_ATTACKDOWN, 1);           // buttons count as held
    S(pl, P_STATE, PST_LIVE);
    S(pl, P_HEALTH, 100);                                  // TODO(flow): patch Misc "Initial Health" (unused by Freedoom)
    S(pl, P_READYWEAPON, 1); S(pl, P_PENDINGWEAPON, 1);    // pistol
    S(pl, P_WEAPONOWNED + 0, 1); S(pl, P_WEAPONOWNED + 1, 1);   // fist and pistol
    S(pl, P_AMMO + 0, 50);                                 // 50 bullets
    S(pl, P_MAXAMMO + 0, 200); S(pl, P_MAXAMMO + 1, 50); S(pl, P_MAXAMMO + 2, 300); S(pl, P_MAXAMMO + 3, 50);
}

// =====================================================================================
// 04 §7.2 / §7.3 rebirth at a start
// =====================================================================================
static void G_QueueBody(int32_t mo) {      // 04 §7.2 testing step 2: queue of 32 bodies
    if (bodyqueslot >= 32) P_RemoveMobj(bodyque[bodyqueslot % 32]);
    bodyque[bodyqueslot % 32] = mo;
    bodyqueslot++;
}

// 04 §7.2 fog shift table (raw), by direction / 45 (values from 180 deg on: original mistake kept)
static const int32_t fog_dx[8] = { 1310700, 926460, -500, -927160, 500, 1311720, 500, 927160 };
static const int32_t fog_dy[8] = { 500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720 };

int G_CheckSpot(int playernum, int32_t mthing) {
    fixed_t x = map_to_fixed(G(mthing, ST_X)), y = map_to_fixed(G(mthing, ST_Y));
    int32_t mo = G(PL(playernum), P_MO);
    if (!mo) {
        // 04 §7.3: while the level is loaded (no body yet): free unless the body of a lower-numbered
        // player in the game stands at exactly its x and y
        for (int i = 0; i < playernum; i++) {
            int32_t o = G(PL(i), P_MO);
            if (ingame(i) && o && G(o, MO_X) == x && G(o, MO_Y) == y) return 0;
        }
        return 1;
    }
    if (!P_CheckPosition(mo, x, y)) return 0;              // step 1: position check of the old body
    G_QueueBody(mo);                                       // step 2
    int32_t sec = G(R_PointInSubsector(x, y), SS_SECTOR);  // step 3: fog
    int d = (G(mthing, ST_ANGLE) / 45) & 7;                // C division truncates; angle wraps mod 8 x 45
    int32_t fog = P_SpawnMobj((int32_t)((uint32_t)x + (uint32_t)fog_dx[d]), (int32_t)((uint32_t)y + (uint32_t)fog_dy[d]),
                              G(sec, SEC_FLOORH), MT_TELEPORT_FOG);
    if (G(PL(consoleplayer), P_VIEWZ) != 1) S_StartSound(fog, SFX_TELEPT);   // step 4
    return 1;
}

// 04 §7.3
void G_DeathMatchSpawnPlayer(int playernum) {
    int sel = numdmstarts;
    if (sel < 4) I_Error("Only %d deathmatch spots, 4 required", sel);
    for (int j = 0; j < 20; j++) {
        int i = P_Random() % sel;
        int32_t st = DMSTARTS_BASE + i * 8;
        if (G_CheckSpot(playernum, st)) { S(st, ST_TYPE, playernum + 1); P_SpawnPlayer(st); return; }
    }
    int32_t own = PSTARTS_BASE + playernum * 8;            // after 20 failures: own start
    if (!G(own, ST_VALID)) {
        if (g_loading_level) I_Error("no start for player %d", playernum + 1);
        return;                                            // keeps the old body, still waits to be reborn
    }
    P_SpawnPlayer(own);
}

// 01 §5.1 / 04 §7.2
static void G_DoReborn(int p) {
    if (!netgame) { gameaction = GA_LOADLEVEL; return; }   // the whole level starts again
    int32_t mo = G(PL(p), P_MO);
    if (mo) S(mo, MO_PLAYER, 0);                           // 04 §7.2 step 1: an ordinary corpse
    if (deathmatch) { G_DeathMatchSpawnPlayer(p); return; }   // step 2
    int32_t own = PSTARTS_BASE + p * 8;                    // step 3
    if (G_CheckSpot(p, own)) { P_SpawnPlayer(own); return; }
    for (int i = 0; i < 4; i++) {
        int32_t st = PSTARTS_BASE + i * 8;
        if (G_CheckSpot(p, st)) {
            S(st, ST_TYPE, p + 1); P_SpawnPlayer(st); S(st, ST_TYPE, i + 1);   // fake as this player, restore
            return;
        }
    }
    P_SpawnPlayer(own);                                    // stuck inside something
}

// =====================================================================================
// 01 §4 starting games and levels
// =====================================================================================
void G_DoLoadLevel(void) {
    levelstarttic = gametic;
    if (wipegamestate == GS_LEVEL) wipegamestate = -1;     // 01 §4.2 step 1: melt even from level to level
    gamestate = GS_LEVEL;
    for (int i = 0; i < 4; i++) {                          // step 2
        if (ingame(i) && G(PL(i), P_STATE) == PST_DEAD) S(PL(i), P_STATE, PST_REBORN);
        for (int j = 0; j < 4; j++) S(PL(i), P_FRAGS + j, 0);
    }
    // step 3 = 03 §3; the caller does 03 §3 steps 1..3:
    totalkills = totalitems = totalsecret = 0;             // 03 §3 step 1
    for (int i = 0; i < 4; i++) { S(PL(i), P_KILLCOUNT, 0); S(PL(i), P_ITEMCOUNT, 0); S(PL(i), P_SECRETCOUNT, 0); }
    wminfo_maxfrags = 0; wminfo_partime = 180;
    S(PL(consoleplayer), P_VIEWZ, 1);                      // 03 §3 step 2: mark "no tic has run yet"
    S_Start();                                             // 03 §3 step 3
    bodyqueslot = 0;                                       // 03 §3 step 6 (body queue emptied)
    for (int i = 0; i < 4; i++) S(PL(i), P_TURBOMARK, 0);  // 01 §3.3 step 3: level start removes marks
    { uint32_t n0, n1; name8("F_SKY1", &n0, &n1); skyflatnum = R_CheckFlatNumForName(n0, n1); }
    g_loading_level = 1;
    P_SetupLevel(gameepisode, gamemap);                    // 03 §3 steps 4..10
    g_loading_level = 0;
    displayplayer = consoleplayer;                         // step 4
    gameaction = GA_NOTHING;
    paused = 0;                                            // step 5 (input state is not modelled)
}

// 01 §4.4 fast monsters (old skill = gameskill)
static void G_FastMonsters(int skill) {
    if (fastparm || (skill == 4 && gameskill != 4)) {
        for (int i = 477; i <= 489; i++) states[i][ST_TICS] >>= 1;
        mobjinfo[MT_BARON_SHOT][MI_SPEED] = 20 * FRACUNIT;
        mobjinfo[MT_CACODEMON_SHOT][MI_SPEED] = 20 * FRACUNIT;
        mobjinfo[MT_IMP_SHOT][MI_SPEED] = 20 * FRACUNIT;
    } else if (skill != 4 && gameskill == 4) {
        for (int i = 477; i <= 489; i++) states[i][ST_TICS] <<= 1;
        mobjinfo[MT_BARON_SHOT][MI_SPEED] = 15 * FRACUNIT;
        mobjinfo[MT_CACODEMON_SHOT][MI_SPEED] = 10 * FRACUNIT;
        mobjinfo[MT_IMP_SHOT][MI_SPEED] = 10 * FRACUNIT;
    }
}

// 01 §4.1
void G_InitNew(int skill, int episode, int map) {
    if (paused) { paused = 0; S_ResumeSound(); }           // step 1
    if (skill > 4) skill = 4;                              // step 2
    if (is_ultimate) { if (episode == 0) episode = 4; }    // step 3 (16 §16.5.17)
    else { if (episode < 1) episode = 1; if (episode > 3) episode = 3; }
    if (gamemode_edition == EDITION_SHAREWARE && episode > 1) episode = 1;
    if (map < 1) map = 1;                                  // step 4
    if (!is_doom2 && map > 9) map = 9;
    M_ClearRandom();                                       // step 5
    respawnmonsters = (skill == 4 || respawnparm);         // step 6
    G_FastMonsters(skill);                                 // step 7
    for (int i = 0; i < 4; i++) S(PL(i), P_STATE, PST_REBORN);   // step 8
    usergame = 1; paused = 0; demoplayback = 0; automapactive = 0; viewactive = 1;   // step 9
    gameepisode = episode; gamemap = map; gameskill = skill;
    // step 10: the sky (13 #11: only here)
    const char *sky = "SKY1";
    if (is_doom2) sky = map < 12 ? "SKY1" : map < 21 ? "SKY2" : "SKY3";
    else if (episode == 2) sky = "SKY2"; else if (episode == 3) sky = "SKY3"; else if (episode == 4) sky = "SKY4";
    { uint32_t n0, n1; name8(sky, &n0, &n1); sky_texture = R_CheckTextureNumForName(n0, n1);
      if (sky_texture < 0) I_Error("R_TextureNumForName: %s not found", sky); }
    G_DoLoadLevel();                                       // step 11
}

// 01 §4.3 new game from the menu or a cheat (pending change)
void G_DeferedInitNew(int skill, int episode, int map) {
    d_skill = skill; d_episode = episode; d_map = map; gameaction = GA_NEWGAME;
}
static void G_DoNewGame(void) {
    demoplayback = 0; netdemo = 0; netgame = 0; deathmatch = 0;
    for (int i = 1; i < 4; i++) S(PL(i), P_INGAME, 0);
    consoleplayer = 0;
    respawnparm = 0; fastparm = 0; nomonsters = 0;
    G_InitNew(d_skill, d_episode, d_map);
    gameaction = GA_NOTHING;
}

// =====================================================================================
// 12 §3 playback
// =====================================================================================
void G_DeferedPlayDemo(int demonum) { demo_pending = demonum; gameaction = GA_PLAYDEMO; }

static void G_DoPlayDemo(void) {
    char nm[8]; uint32_t n0, n1;
    gameaction = GA_NOTHING;
    snprintf(nm, sizeof nm, "DEMO%d", demo_pending);
    name8(nm, &n0, &n1);
    demo_lump = W_GetNumForName(n0, n1);                   // missing: fatal (01 §7, 12 §3.1)
    demo_p = W_LumpPos(demo_lump); demo_end = demo_p + W_LumpLen(demo_lump);
    int ver = RB(demo_p++);                                // step 1 (12 §1.4, 16 §16.5.18)
    if (ver != 109) I_Error("Demo is from a different game version! (read %d, expected 109)", ver);
    int skill = RB(demo_p++), episode = RB(demo_p++), map = RB(demo_p++);
    deathmatch = RB(demo_p++); respawnparm = RB(demo_p++); fastparm = RB(demo_p++); nomonsters = RB(demo_p++);   // step 2
    consoleplayer = RB(demo_p++);
    for (int i = 0; i < 4; i++) S(PL(i), P_INGAME, RB(demo_p++) != 0);
    netgame = netdemo = 0;
    if (ingame(1)) { netgame = 1; netdemo = 1; }           // step 3 (mistake kept: only player 1)
    G_InitNew(skill, episode, map);                        // step 4
    usergame = 0;                                          // step 5
    demoplayback = 1;
}

// 12 §3.3 end of a playback
static void G_CheckDemoStatus(void) {
    if (singledemo) { quit_requested = 1; quit_reason = "demo ended"; return; }   // -playdemo: program ends here
    demoplayback = 0; netdemo = 0; netgame = 0; deathmatch = 0;
    for (int i = 1; i < 4; i++) S(PL(i), P_INGAME, 0);
    respawnparm = 0; fastparm = 0; nomonsters = 0;
    consoleplayer = 0;
    D_AdvanceDemo();
}

// 12 §3.2 / §1.2 / §1.3
static void G_ReadDemoTiccmd(int32_t pl) {
    if (demo_p + 4 > demo_end || RB(demo_p) == 0x80) { G_CheckDemoStatus(); return; }
    S(pl, P_CMD_FWD, (int8_t)RB(demo_p));
    S(pl, P_CMD_SIDE, (int8_t)RB(demo_p + 1));
    S(pl, P_CMD_TURN, (int16_t)(RB(demo_p + 2) << 8));
    S(pl, P_CMD_BUTTONS, RB(demo_p + 3));
    demo_p += 4;
}

// =====================================================================================
// 01 §7 title loop
// =====================================================================================
void D_AdvanceDemo(void) { advancedemo = 1; }

void D_DoAdvanceDemo(void) {
    uint32_t n0, n1;
    S(PL(consoleplayer), P_STATE, PST_LIVE);              // the local player is alive
    advancedemo = 0; usergame = 0; paused = 0; gameaction = GA_NOTHING;
    demosequence = (demosequence + 1) % (is_ultimate ? 7 : 6);   // 16 §16.5.19
    const char *page = 0;
    switch (demosequence) {
    case 0:
        pagetic = is_doom2 ? 35 * 11 : 170; page = "TITLEPIC";
        S_StartMusic(is_doom2 ? MUS_DM2TTL : MUS_INTRO, 0);   // 11 §5.2: doesn't loop
        break;
    case 1: G_DeferedPlayDemo(1); break;
    case 2: pagetic = 200; page = "CREDIT"; break;
    case 3: G_DeferedPlayDemo(2); break;
    case 4:
        if (is_doom2) { pagetic = 35 * 11; page = "TITLEPIC"; S_StartMusic(MUS_DM2TTL, 0); }
        else { pagetic = 200; page = is_ultimate ? "CREDIT" : "HELP2"; }
        break;
    case 5: G_DeferedPlayDemo(3); break;
    case 6: G_DeferedPlayDemo(4); break;
    }
    if (page) { gamestate = GS_DEMOSCREEN; name8(page, &n0, &n1); page_lump = W_GetNumForName(n0, n1); }
}

void D_StartTitle(void) { gameaction = GA_NOTHING; demosequence = -1; D_AdvanceDemo(); }

// 01 §7: the page counter goes down by 1 per tic, the page ends when it falls below 0
static void D_PageTicker(void) { if (--pagetic < 0) D_AdvanceDemo(); }

// =====================================================================================
// 01 §6 finishing a level
// =====================================================================================
void G_ExitLevel(void) { secretexit = 0; gameaction = GA_COMPLETED; }

void G_SecretExitLevel(void) {             // 01 §6.1: counts as normal in a Doom II file without MAP31
    uint32_t n0, n1; name8("MAP31", &n0, &n1);
    secretexit = !(is_doom2 && W_CheckNumForName(n0, n1) < 0);
    gameaction = GA_COMPLETED;
}

void G_PlayerFinishLevel(int p) {          // 01 §6.2 step 1
    int32_t pl = PL(p);
    for (int i = 0; i < 6; i++) { S(pl, P_POWERS + i, 0); S(pl, P_CARDS + i, 0); }
    int32_t mo = G(pl, P_MO);
    if (mo) S(mo, MO_FLAGS, G(mo, MO_FLAGS) & ~MF_SHADOWED);
    S(pl, P_EXTRALIGHT, 0); S(pl, P_FIXEDCMAP, 0); S(pl, P_DAMAGECOUNT, 0); S(pl, P_BONUSCOUNT, 0);
}

// 01 §6.5 par times (seconds)
static const int pars[4][10] = {
    {0}, {0, 30, 75, 120, 90, 165, 180, 180, 30, 165}, {0, 90, 90, 90, 120, 90, 360, 240, 30, 170},
    {0, 90, 45, 90, 150, 90, 90, 165, 30, 135} };
static const int cpars[32] = {
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150,
    420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30 };

static void WI_Start(void);
static void F_StartFinale(void);

// 01 §6.2
static void G_DoCompleted(void) {
    gameaction = GA_NOTHING;
    levels_completed++;
    for (int i = 0; i < 4; i++) if (ingame(i)) G_PlayerFinishLevel(i);   // step 1
    automapactive = 0;                                                 // step 2
    if (!is_doom2) {
        if (gamemap == 8) { gameaction = GA_VICTORY; return; }        // step 3
        if (gamemap == 9) for (int i = 0; i < 4; i++) S(PL(i), P_DIDSECRET, 1);   // step 4
    }
    wminfo_didsecret = G(PL(consoleplayer), P_DIDSECRET);
    wi_epsd = gameepisode - 1;
    wminfo_last = gamemap - 1;
    // step 5: 01 §6.3 the next map (0-based); "unchanged" keeps the last value (mistake kept)
    if (is_doom2) {
        if (secretexit) { if (gamemap == 15) wminfo_next = 30; else if (gamemap == 31) wminfo_next = 31; }
        else { if (gamemap == 31 || gamemap == 32) wminfo_next = 15; else wminfo_next = gamemap; }
    } else {
        if (secretexit) wminfo_next = 8;
        else if (gamemap == 9) {
            switch (gameepisode) { case 1: wminfo_next = 3; break; case 2: wminfo_next = 5; break;
                                   case 3: wminfo_next = 6; break; case 4: wminfo_next = 2; break; }
        } else wminfo_next = gamemap;
    }
    lastnext_map = wminfo_next + 1;
    wminfo_maxkills = totalkills; wminfo_maxitems = totalitems; wminfo_maxsecret = totalsecret;
    wminfo_maxfrags = 0;
    // 01 §6.5
    if (is_doom2) wminfo_partime = gamemap <= 32 ? 35 * cpars[gamemap - 1] : -168538955;   // MAP33: raw, not multiplied
    else if (gameepisode <= 3) wminfo_partime = 35 * pars[gameepisode][gamemap];
    else if (gameepisode == 4) wminfo_partime = 35 * cpars[gamemap];   // Doom II time of map m + 1
    else wminfo_partime = 0;     // TODO(flow): episode >= 5 reads unknown memory in the original
    wminfo_pnum = consoleplayer;
    for (int i = 0; i < 4; i++) {
        int32_t pl = PL(i);
        wi_plyr_in[i] = ingame(i); wi_plyr_kills[i] = G(pl, P_KILLCOUNT); wi_plyr_items[i] = G(pl, P_ITEMCOUNT);
        wi_plyr_secret[i] = G(pl, P_SECRETCOUNT); wi_plyr_time[i] = leveltime;
        for (int j = 0; j < 4; j++) wi_plyr_frags[i][j] = G(pl, P_FRAGS + j);
    }
    gamestate = GS_INTERMISSION;                                       // step 6
    viewactive = 0; automapactive = 0;
    WI_Start();
}

// 01 §6.4 (called when the intermission ends)
void G_WorldDone(void) {
    gameaction = GA_WORLDDONE;
    if (secretexit) S(PL(consoleplayer), P_DIDSECRET, 1);
    if (is_doom2) {
        switch (gamemap) {
        case 15: case 31: if (!secretexit) break; /* fall through */
        case 6: case 11: case 20: case 30: F_StartFinale(); break;
        }
    }
}

static void G_DoWorldDone(void) {
    gamestate = GS_LEVEL;
    gamemap = wminfo_next + 1;
    G_DoLoadLevel();
    gameaction = GA_NOTHING;
    viewactive = 1;
}

// =====================================================================================
// 10 §5 intermission (tic logic and display draws)
// =====================================================================================
#define bcnt intermission_tics
// 10 §5.7 animations of episodes 1..3 (Doom 1): count, period (tics per picture), pictures, type, level
enum { ANIM_ALWAYS = 0, ANIM_LEVEL = 2 };
static const int wi_nanims[3] = { 10, 9, 6 };
static int anim_type(int e, int i) { return e == 1 ? ANIM_LEVEL : ANIM_ALWAYS; }
static int anim_period(int e, int i) { return (e == 2 && i == 5) ? TICRATE / 4 : TICRATE / 3; }
static int anim_pics(int e, int i) { return (e == 1 && i != 7) ? 1 : 3; }
static int anim_level(int e, int i) { return i < 7 ? i + 1 : 8; }   // episode 2: shown if next == this

static void WI_initAnimatedBack(void) {
    if (is_doom2 || wi_epsd > 2) return;
    for (int i = 0; i < wi_nanims[wi_epsd]; i++) {
        wi_anim_ctr[i] = -1;
        if (anim_type(wi_epsd, i) == ANIM_ALWAYS)           // one display draw each (episodes 1 and 3)
            wi_anim_next[i] = bcnt + 1 + (M_Random() % anim_period(wi_epsd, i));
        else wi_anim_next[i] = bcnt + 1;
    }
}
static void WI_updateAnimatedBack(void) {
    if (is_doom2 || wi_epsd > 2) return;
    for (int i = 0; i < wi_nanims[wi_epsd]; i++) {
        if (bcnt != wi_anim_next[i]) continue;
        if (anim_type(wi_epsd, i) == ANIM_ALWAYS) {
            if (++wi_anim_ctr[i] >= anim_pics(wi_epsd, i)) wi_anim_ctr[i] = 0;
            wi_anim_next[i] = bcnt + anim_period(wi_epsd, i);
        } else if (!(wi_state == WI_STATCOUNT && i == 7) && wminfo_next == anim_level(wi_epsd, i)) {
            wi_anim_ctr[i]++;
            if (wi_anim_ctr[i] == anim_pics(wi_epsd, i)) wi_anim_ctr[i]--;
            wi_anim_next[i] = bcnt + anim_period(wi_epsd, i);
        }
    }
}

static int WI_fragSum(int p) {
    int f = 0;
    for (int i = 0; i < 4; i++) if (wi_plyr_in[i] && i != p) f += wi_plyr_frags[p][i];
    return f - wi_plyr_frags[p][p];
}

static void WI_initNoState(void) { wi_state = WI_NOSTATE; wi_accelerate = 0; wi_cnt = 10; }
static void WI_initShowNextLoc(void) {
    wi_state = WI_SHOWNEXTLOC; wi_accelerate = 0; wi_cnt = 4 * TICRATE;
    WI_initAnimatedBack();
}
static void WI_nextPhase(void) { if (is_doom2) WI_initNoState(); else WI_initShowNextLoc(); }

static void WI_Start(void) {
    // WI_initVariables
    wi_accelerate = 0; wi_cnt = 0; bcnt = 0;
    if (!wminfo_maxkills) wminfo_maxkills = 1;             // 10 §5.4: total 0 counts as 1
    if (!wminfo_maxitems) wminfo_maxitems = 1;
    if (!wminfo_maxsecret) wminfo_maxsecret = 1;
    if (gamemode_edition != EDITION_RETAIL && wi_epsd > 2) wi_epsd -= 3;   // 16 §16.6
    wi_state = WI_STATCOUNT; wi_cntpause = TICRATE;
    if (deathmatch) {                                      // 10 §5.6
        wi_spstate = 1;
        for (int i = 0; i < 4; i++) if (wi_plyr_in[i]) {
            for (int j = 0; j < 4; j++) if (wi_plyr_in[j]) wi_dm_frags[i][j] = 0;
            wi_dm_totals[i] = 0;
        }
    } else if (netgame) {                                  // 10 §5.5
        wi_spstate = 1;
        for (int i = 0; i < 4; i++) {
            if (!wi_plyr_in[i]) continue;
            wi_cnt_kills[i] = wi_cnt_items[i] = wi_cnt_secret[i] = wi_cnt_frags[i] = 0;
            wi_dofrags += WI_fragSum(i);                   // not reset: +1 after a shown table (mistake kept)
        }
        wi_dofrags = !!wi_dofrags;
    } else {                                               // 10 §5.4
        wi_spstate = 1;
        wi_cnt_kills[0] = wi_cnt_items[0] = wi_cnt_secret[0] = -1;
        wi_cnt_time = wi_cnt_par = -1;
    }
    WI_initAnimatedBack();
}

static void WI_checkForAccelerate(void) {                  // 10 §5.2 step 2
    for (int i = 0; i < 4; i++) {
        if (!ingame(i)) continue;
        int32_t pl = PL(i); int b = G(pl, P_CMD_BUTTONS);
        if (b & 1) { if (!G(pl, P_ATTACKDOWN)) wi_accelerate = 1; S(pl, P_ATTACKDOWN, 1); }
        else S(pl, P_ATTACKDOWN, 0);
        if (b & 2) { if (!G(pl, P_USEDOWN)) wi_accelerate = 1; S(pl, P_USEDOWN, 1); }
        else S(pl, P_USEDOWN, 0);
    }
}

static void WI_updateStats(void) {                         // 10 §5.4
    int me = wminfo_pnum;
    int gk = wi_plyr_kills[me] * 100 / wminfo_maxkills, gi = wi_plyr_items[me] * 100 / wminfo_maxitems;
    int gs = wi_plyr_secret[me] * 100 / wminfo_maxsecret, gt = wi_plyr_time[me] / TICRATE, gp = wminfo_partime / TICRATE;
    WI_updateAnimatedBack();
    if (wi_accelerate && wi_spstate != 10) {
        wi_accelerate = 0;
        wi_cnt_kills[0] = gk; wi_cnt_items[0] = gi; wi_cnt_secret[0] = gs; wi_cnt_time = gt; wi_cnt_par = gp;
        S_StartSound(0, SFX_BAREXP);
        wi_spstate = 10;
    }
    if (wi_spstate == 2 || wi_spstate == 4 || wi_spstate == 6) {
        int *c = wi_spstate == 2 ? &wi_cnt_kills[0] : wi_spstate == 4 ? &wi_cnt_items[0] : &wi_cnt_secret[0];
        int goal = wi_spstate == 2 ? gk : wi_spstate == 4 ? gi : gs;
        *c += 2;
        if (!(bcnt & 3)) S_StartSound(0, SFX_PISTOL);
        if (*c >= goal) { *c = goal; S_StartSound(0, SFX_BAREXP); wi_spstate++; }
    } else if (wi_spstate == 8) {
        if (!(bcnt & 3)) S_StartSound(0, SFX_PISTOL);
        wi_cnt_time += 3;
        if (wi_cnt_time >= gt) wi_cnt_time = gt;
        wi_cnt_par += 3;
        if (wi_cnt_par >= gp) {
            wi_cnt_par = gp;
            if (wi_cnt_time >= gt) { S_StartSound(0, SFX_BAREXP); wi_spstate++; }
        }
    } else if (wi_spstate == 10) {
        if (wi_accelerate) { S_StartSound(0, SFX_SGCOCK); WI_nextPhase(); }
    } else if (wi_spstate & 1) {
        if (!--wi_cntpause) { wi_spstate++; wi_cntpause = TICRATE; }
    }
}

static void WI_updateNetgameStats(void) {                  // 10 §5.5
    int stillticking;
    WI_updateAnimatedBack();
    if (wi_accelerate && wi_spstate != 10) {
        wi_accelerate = 0;
        for (int i = 0; i < 4; i++) {
            if (!wi_plyr_in[i]) continue;
            wi_cnt_kills[i] = wi_plyr_kills[i] * 100 / wminfo_maxkills;
            wi_cnt_items[i] = wi_plyr_items[i] * 100 / wminfo_maxitems;
            wi_cnt_secret[i] = wi_plyr_secret[i] * 100 / wminfo_maxsecret;
            if (wi_dofrags) wi_cnt_frags[i] = WI_fragSum(i);
        }
        S_StartSound(0, SFX_BAREXP);
        wi_spstate = 10;
    }
    if (wi_spstate == 2 || wi_spstate == 4 || wi_spstate == 6) {
        if (!(bcnt & 3)) S_StartSound(0, SFX_PISTOL);
        stillticking = 0;
        for (int i = 0; i < 4; i++) {
            if (!wi_plyr_in[i]) continue;
            int *c = wi_spstate == 2 ? &wi_cnt_kills[i] : wi_spstate == 4 ? &wi_cnt_items[i] : &wi_cnt_secret[i];
            int goal = wi_spstate == 2 ? wi_plyr_kills[i] * 100 / wminfo_maxkills
                     : wi_spstate == 4 ? wi_plyr_items[i] * 100 / wminfo_maxitems : wi_plyr_secret[i] * 100 / wminfo_maxsecret;
            *c += 2;
            if (*c >= goal) *c = goal; else stillticking = 1;
        }
        if (!stillticking) {
            S_StartSound(0, SFX_BAREXP);
            wi_spstate += (wi_spstate == 6) ? 1 + 2 * !wi_dofrags : 1;
        }
    } else if (wi_spstate == 8) {
        if (!(bcnt & 3)) S_StartSound(0, SFX_PISTOL);
        stillticking = 0;
        for (int i = 0; i < 4; i++) {
            if (!wi_plyr_in[i]) continue;
            int fsum = WI_fragSum(i);
            wi_cnt_frags[i] += 1;
            if (wi_cnt_frags[i] >= fsum) wi_cnt_frags[i] = fsum; else stillticking = 1;
        }
        if (!stillticking) { S_StartSound(0, SFX_PLDETH); wi_spstate++; }
    } else if (wi_spstate == 10) {
        if (wi_accelerate) { S_StartSound(0, SFX_SGCOCK); WI_nextPhase(); }
    } else if (wi_spstate & 1) {
        if (!--wi_cntpause) { wi_spstate++; wi_cntpause = TICRATE; }
    }
}

static void WI_updateDeathmatchStats(void) {               // 10 §5.6
    WI_updateAnimatedBack();
    if (wi_accelerate && wi_spstate != 4) {
        wi_accelerate = 0;
        for (int i = 0; i < 4; i++) if (wi_plyr_in[i]) {
            for (int j = 0; j < 4; j++) if (wi_plyr_in[j]) wi_dm_frags[i][j] = wi_plyr_frags[i][j];
            wi_dm_totals[i] = WI_fragSum(i);
        }
        S_StartSound(0, SFX_BAREXP);
        wi_spstate = 4;
    }
    if (wi_spstate == 2) {
        if (!(bcnt & 3)) S_StartSound(0, SFX_PISTOL);
        int stillticking = 0;
        for (int i = 0; i < 4; i++) if (wi_plyr_in[i]) {
            for (int j = 0; j < 4; j++) if (wi_plyr_in[j] && wi_dm_frags[i][j] != wi_plyr_frags[i][j]) {
                if (wi_plyr_frags[i][j] < 0) wi_dm_frags[i][j]--; else wi_dm_frags[i][j]++;
                if (wi_dm_frags[i][j] > 99) wi_dm_frags[i][j] = 99;
                if (wi_dm_frags[i][j] < -99) wi_dm_frags[i][j] = -99;
                stillticking = 1;
            }
            wi_dm_totals[i] = WI_fragSum(i);
            if (wi_dm_totals[i] > 99) wi_dm_totals[i] = 99;
            if (wi_dm_totals[i] < -99) wi_dm_totals[i] = -99;
        }
        if (!stillticking) { S_StartSound(0, SFX_BAREXP); wi_spstate++; }
    } else if (wi_spstate == 4) {
        if (wi_accelerate) { S_StartSound(0, SFX_SLOP); WI_nextPhase(); }
    } else if (wi_spstate & 1) {
        if (!--wi_cntpause) { wi_spstate++; wi_cntpause = TICRATE; }
    }
}

static void WI_Ticker(void) {                              // 10 §5.2
    bcnt++;                                                // step 1
    if (bcnt == 1) S_StartMusic(is_doom2 ? MUS_DM2INT : MUS_INTER, 1);
    WI_checkForAccelerate();                               // step 2
    switch (wi_state) {                                    // step 3
    case WI_STATCOUNT:
        if (deathmatch) WI_updateDeathmatchStats(); else if (netgame) WI_updateNetgameStats(); else WI_updateStats();
        break;
    case WI_SHOWNEXTLOC:
        WI_updateAnimatedBack();
        if (!--wi_cnt || wi_accelerate) WI_initNoState();
        else wi_pointeron = (wi_cnt & 31) < 20;
        break;
    case WI_NOSTATE:
        WI_updateAnimatedBack();
        if (!--wi_cnt) G_WorldDone();                      // the intermission is over
        break;
    }
}
#undef bcnt

// =====================================================================================
// 10 §6 finale
// =====================================================================================
static const char *const bgflat_default[11] = {
    "FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3", "SLIME16", "RROCK14", "RROCK07", "RROCK17", "RROCK13", "RROCK19", "BOSSBACK" };
void F_FlatName(uint32_t *n0, uint32_t *n1) {              // background of the finale (patched name wins, 15 §4)
    int i = finalestage == 2 ? BG_CAST : finale_flatidx;
    if (deh_bgflat[i][0]) { *n0 = deh_bgflat[i][0]; *n1 = deh_bgflat[i][1]; }
    else name8(bgflat_default[i], n0, n1);
}

static void F_StartFinale(void) {                          // 10 §6.1
    gameaction = GA_NOTHING; gamestate = GS_FINALE; viewactive = 0; automapactive = 0;
    if (!is_doom2) {
        S_StartMusic(MUS_VICTOR, 1);
        switch (gameepisode) {
        case 2: finale_text = TXT_FINALE_E2; finale_flatidx = BG_E2; break;
        case 3: finale_text = TXT_FINALE_E3; finale_flatidx = BG_E3; break;
        case 4: finale_text = TXT_FINALE_E4; finale_flatidx = BG_E4; break;
        default: finale_text = TXT_FINALE_E1; finale_flatidx = BG_E1; break;   // TODO(flow): episode >= 5
        }
    } else {
        S_StartMusic(MUS_READ_M, 1);
        switch (gamemap) {
        case 6: finale_text = TXT_FINALE_MAP06; finale_flatidx = BG_06; break;
        case 11: finale_text = TXT_FINALE_MAP11; finale_flatidx = BG_11; break;
        case 15: finale_text = TXT_FINALE_MAP15; finale_flatidx = BG_15; break;
        case 20: finale_text = TXT_FINALE_MAP20; finale_flatidx = BG_20; break;
        case 30: finale_text = TXT_FINALE_MAP30; finale_flatidx = BG_30; break;
        case 31: finale_text = TXT_FINALE_MAP31; finale_flatidx = BG_31; break;
        }
    }
    finalestage = 0; finale_tics = 0;
}

// 10 §6.3 the cast
static const uint8_t castorder[17] = {
    MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT,
    MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND,
    MT_CYBERDEMON, MT_PLAYER };
static int cast_sound(int st) {
    switch (st) {
    case 154: return SFX_DSHTGN;
    case 185: return SFX_PISTOL;
    case 218: return SFX_SHOTGN;
    case 256: return SFX_VILATK;
    case 336: return SFX_SKESWG;
    case 338: return SFX_SKEPCH;
    case 340: return SFX_SKEATK;
    case 377: case 380: case 383: return SFX_FIRSHT;
    case 417: case 418: case 419: return SFX_SHOTGN;
    case 454: return SFX_CLAW;
    case 486: return SFX_SGTATK;
    case 505: case 538: case 567: return SFX_FIRSHT;
    case 590: return SFX_SKLATK;
    case 616: case 617: return SFX_SHOTGN;
    case 648: return SFX_PLASMA;
    case 685: case 687: case 689: return SFX_RLAUNC;
    case 710: return SFX_SKLATK;
    }
    return 0;
}
static void F_StartCast(void) {
    wipegamestate = -1;                                    // 10 §7: the cast begins with a melt
    castnum = 0;
    caststate = mobjinfo[castorder[0]][MI_SEE_STATE];
    casttics = states[caststate][ST_TICS];
    castdeath = 0; finalestage = 2; castframes = 0; castonmelee = 0; castattacking = 0;
    S_StartMusic(MUS_EVIL, 1);
}
static void F_CastTicker(void) {
    if (--casttics > 0) return;
    int t = castorder[castnum], stop = 0;
    if (states[caststate][ST_TICS] == -1 || states[caststate][ST_NEXT] == 0) {   // step 1
        castnum++; castdeath = 0;
        if (castnum == 17) castnum = 0;
        t = castorder[castnum];
        if (mobjinfo[t][MI_SEE_SOUND]) S_StartSound(0, mobjinfo[t][MI_SEE_SOUND]);
        caststate = mobjinfo[t][MI_SEE_STATE];
        castframes = 0;
    } else {
        if (caststate == 154) stop = 1;                    // step 2
        else {                                             // step 3
            caststate = states[caststate][ST_NEXT];
            castframes++;
            int sfx = cast_sound(caststate);
            if (sfx) S_StartSound(0, sfx);
        }
    }
    if (!stop && castframes == 12) {                       // step 4
        castattacking = 1;
        caststate = castonmelee ? mobjinfo[t][MI_MELEE_STATE] : mobjinfo[t][MI_MISSILE_STATE];
        castonmelee ^= 1;
        if (caststate == 0)
            caststate = castonmelee ? mobjinfo[t][MI_MELEE_STATE] : mobjinfo[t][MI_MISSILE_STATE];
    }
    if (stop || (castattacking && (castframes == 24 || caststate == mobjinfo[t][MI_SEE_STATE]))) {   // step 5
        castattacking = 0; castframes = 0;
        caststate = mobjinfo[t][MI_SEE_STATE];
    }
    casttics = states[caststate][ST_TICS];                 // step 6
    if (casttics == -1) casttics = 15;
}
// TODO(flow): 10 §6.3 keys during the cast (death of a character) -- input events are not modelled

static void F_Ticker(void) {                               // 10 §6.1 each tic
    if (is_doom2 && finale_tics > 50) {                    // step 1: any of the four players, in game or not
        int i;
        for (i = 0; i < 4; i++) if (G(PL(i), P_CMD_BUTTONS)) break;
        if (i < 4) { if (gamemap == 30) F_StartCast(); else gameaction = GA_WORLDDONE; }
    }
    finale_tics++;                                         // step 2
    if (finalestage == 2) { F_CastTicker(); return; }      // step 3
    if (is_doom2) return;
    if (!finalestage && finale_tics > D_TextLen(finale_text) * 3 + 250) {   // step 4
        finale_tics = 0; finalestage = 1;
        wipegamestate = -1;
        if (gameepisode == 3) S_StartMusic(MUS_BUNNY, 0);
    }
}

// =====================================================================================
// 10 §7 screen melt: display draws of one picture
// =====================================================================================
void D_Display(void) {
    int wipe = gamestate != wipegamestate;                 // 10 §0.4 step 2
    wipegamestate = gamestate;
    if (wipe) for (int i = 0; i < 320; i++) M_Random();    // 10 §7 / 09: 320 display draws at the start
}

// =====================================================================================
// 01 §3.1 "the level" steps 1-2
// =====================================================================================
int G_LevelRuns(void) {
    if (paused) return 0;
    if (menuactive && !netgame && !demoplayback && G(PL(consoleplayer), P_VIEWZ) != 1) return 0;
    return 1;
}

static const int turbo_names[4] = { TXT_CHAT_PLAYER_0, TXT_CHAT_PLAYER_1, TXT_CHAT_PLAYER_2, TXT_CHAT_PLAYER_3 };

// =====================================================================================
// 01 §3.1 one tic, steps 2..8
// =====================================================================================
void G_Ticker(void) {
    // step 2: the title loop takes its next step
    if (advancedemo) D_DoAdvanceDemo();
    // step 3: rebirth, in number order
    for (int i = 0; i < 4; i++) if (ingame(i) && G(PL(i), P_STATE) == PST_REBORN) G_DoReborn(i);
    // step 4: pending changes (§3.2); one may leave another one pending
    while (gameaction != GA_NOTHING) {
        switch (gameaction) {
        case GA_LOADLEVEL: G_DoLoadLevel(); break;
        case GA_NEWGAME: G_DoNewGame(); break;
        case GA_LOADGAME: I_Error("loading saved games is not modelled");   // TODO(flow)
        case GA_SAVEGAME:   // TODO(flow): no file is written; 12 §4.2 step 5 message
            gameaction = GA_NOTHING; P_SetMessage(PL(consoleplayer), TXT_GAME_SAVED); break;
        case GA_PLAYDEMO: G_DoPlayDemo(); break;
        case GA_COMPLETED: G_DoCompleted(); break;
        case GA_VICTORY: F_StartFinale(); break;
        case GA_WORLDDONE: G_DoWorldDone(); break;
        case GA_SCREENSHOT: gameaction = GA_NOTHING; P_SetMessage(PL(consoleplayer), TXT_SCREENSHOT); break;
        default: gameaction = GA_NOTHING; break;
        }
    }
    // step 5: commands (§3.3)
    for (int i = 0; i < 4; i++) {
        if (!ingame(i)) continue;
        int32_t pl = PL(i);
        // 1. the command made for this tic (local input for the local player)
        int loc = i == consoleplayer;
        S(pl, P_CMD_FWD, loc ? input_cmd[0] : 0); S(pl, P_CMD_SIDE, loc ? input_cmd[1] : 0);
        S(pl, P_CMD_TURN, loc ? input_cmd[2] : 0); S(pl, P_CMD_BUTTONS, loc ? input_cmd[3] : 0);
        // 2. playback
        if (demoplayback) { G_ReadDemoTiccmd(pl); if (quit_requested) return; }
        if (!ingame(i)) continue;
        // 3. turbo warning
        if (G(pl, P_CMD_FWD) > 50) S(pl, P_TURBOMARK, 1);
        if (!(gametic & 31) && ((gametic >> 5) & 3) == i && G(pl, P_TURBOMARK)) {
            int32_t cp = PL(consoleplayer);
            S(cp, P_MESSAGE, TXT_TURBO + 1); S(cp, P_MSGARG, turbo_names[i]);   // "%s is turbo!", %s = TXT
            S(pl, P_TURBOMARK, 0);
        }
        // 4. TODO(flow): check values of a network game (not during playback) are not modelled
    }
    // step 6: pause and save buttons (§3.4)
    for (int i = 0; i < 4; i++) {
        if (!ingame(i)) continue;
        int b = G(PL(i), P_CMD_BUTTONS);
        if (!(b & 128)) continue;
        switch (b & 3) {
        case 1: paused ^= 1; if (paused) S_PauseSound(); else S_ResumeSound(); break;
        case 2: savegameslot = (b & 0x1c) >> 2; gameaction = GA_SAVEGAME; break;
        }
    }
    // step 7: the phase does its work
    switch (gamestate) {
    case GS_LEVEL:
        if (G_LevelRuns()) P_Ticker();
        ST_Ticker();
        // TODO(flow): AM_Ticker (automap) not modelled
        HU_Ticker();
        break;
    case GS_INTERMISSION: WI_Ticker(); break;
    case GS_FINALE: F_Ticker(); break;
    case GS_DEMOSCREEN: D_PageTicker(); break;
    }
    // step 8
    gametic++;
}
int levelstarttic;
