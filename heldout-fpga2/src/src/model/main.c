// main.c -- driver of the C reference model (testbench only).  GPLv2.
//   refmodel -iwad <wad> [-gen <dir>] [-playdemo N | -title] [-tics N] [-hash] [-trace [n]]
//            [-ppm <dir> -every N] [-timer n] [-avg]
// Boot order (01 §1.1): core_init, edition/version (16 §16.2), patch (15), R_InitData, switch and
// animation tables; then the beginning (-playdemo: pending playback; otherwise the title loop).
// One tic per picture (like -timedemo, 01 §3.6); the first group of tics draws no picture (01 §3.5).
#include "game.h"
#include <ctype.h>

static int ieq(const char *a, const char *b) {
    for (; *a && *b; a++, b++) if (tolower((unsigned char)*a) != tolower((unsigned char)*b)) return 0;
    return *a == *b;
}
static int lump_counts(const char *name) {     // 16 §16.2.2: a lump that is the very first doesn't count
    uint32_t n0, n1; name8(name, &n0, &n1);
    int l = W_CheckNumForName(n0, n1);
    return l > 0;
}

// 16 §16.2: game by file name, edition by contents, version by the recordings
static void D_IdentifyVersion(const char *wadfile) {
    const char *b = strrchr(wadfile, '/'); b = b ? b + 1 : wadfile;
    int doom2 = -1;
    if (ieq(b, "doom2.wad") || ieq(b, "doom2f.wad") || ieq(b, "freedoom2.wad") || ieq(b, "freedm.wad") ||
        ieq(b, "plutonia.wad") || ieq(b, "tnt.wad") || ieq(b, "hacx.wad")) doom2 = 1;   // TODO(flow): TNT/Plutonia/Hacx rules
    else if (ieq(b, "doom.wad") || ieq(b, "doom1.wad") || ieq(b, "freedoom1.wad") || ieq(b, "chex.wad")) doom2 = 0;
    else {
        for (int l = 0; l < numlumps && doom2 < 0; l++) {
            uint32_t n0, n1, m0, m1, e0, e1; W_LumpName(l, &n0, &n1);
            name8("MAP01", &m0, &m1); name8("E1M1", &e0, &e1);
            if (n0 == m0 && n1 == m1) doom2 = 1; else if (n0 == e0 && n1 == e1) doom2 = 0;
        }
        if (doom2 < 0) I_Error("Unknown or invalid IWAD file.");
    }
    is_doom2 = doom2;
    if (doom2) gamemode_edition = EDITION_COMMERCIAL;
    else gamemode_edition = lump_counts("E4M1") ? EDITION_RETAIL : lump_counts("E3M1") ? EDITION_REGISTERED : EDITION_SHAREWARE;
    // 16 §16.2.3
    is_ultimate = 0;
    if (!doom2 && gamemode_edition == EDITION_RETAIL) is_ultimate = 1;
    else {
        int ver = 109;
        for (int d = 1; d <= 3; d++) {
            char nm[8]; uint32_t n0, n1; snprintf(nm, sizeof nm, "DEMO%d", d); name8(nm, &n0, &n1);
            int l = W_CheckNumForName(n0, n1);
            if (l <= 0) continue;
            int v = RB(W_LumpPos(l));
            if (v <= 4) { ver = 102; break; }
            if (v >= 106 && v <= 109) { ver = v; break; }
        }
        if (ver != 109) fprintf(stderr, "warning: game version %d detected; only 1.9 / Ultimate rules are modelled\n", ver);   // TODO(flow)
    }
}

// one hash line per tic: thinker-order mobjs, sectors, player records
static int hdump;
static uint32_t hmix(uint32_t h, uint32_t w) { if (hdump) fprintf(stderr, "%08x\n", w); return (h ^ w) * 16777619u; }
uint32_t state_hash(void) {
    uint32_t h = 2166136261u;
    static const int mf[] = { MO_X, MO_Y, MO_Z, MO_MOMX, MO_MOMY, MO_MOMZ, MO_ANGLE, MO_STATE, MO_HEALTH, MO_FLAGS, MO_TICS };
    if (gamestate == GS_LEVEL || gamestate == GS_INTERMISSION || gamestate == GS_FINALE) {
        for (int32_t th = G(THCAP, TH_NEXT); th != THCAP && th; th = G(th, TH_NEXT)) {
            if (G(th, TH_KIND) != TK_MOBJ) continue;
            if (hdump) fprintf(stderr, "mobj @%d type %d\n", th, F(th, MO_TYPE));
            for (unsigned i = 0; i < sizeof mf / sizeof mf[0]; i++) h = hmix(h, F(th, mf[i]));
        }
        for (int s = 0; s < numsectors; s++) {
            int32_t sec = SECP(s);
            h = hmix(h, F(sec, SEC_FLOORH)); h = hmix(h, F(sec, SEC_CEILH));
            h = hmix(h, F(sec, SEC_LIGHT)); h = hmix(h, F(sec, SEC_SPECIAL));
        }
    }
    for (int p = 0; p < 4; p++) for (int i = 0; i < PLAYER_SIZE; i++) h = hmix(h, F(PLAYERP(p), i));
    return h;
}

static const char *gsname(int g) {
    static const char *n[] = { "level", "intermission", "finale", "title page" };
    return g >= 0 && g < 4 ? n[g] : "?";
}

static const char *pathmap;
int main(int argc, char **argv) {
    const char *wad = 0, *gen = "../gen", *ppmdir = 0;
    int playdemo = -1, title = 0, maxtics = 0, hash = 0, every = 1;
    for (int i = 1; i < argc; i++) {
        const char *a = argv[i]; int more = i + 1 < argc;
        if (ieq(a, "-iwad") && more) wad = argv[++i];
        else if (ieq(a, "-gen") && more) gen = argv[++i];
        else if (ieq(a, "-playdemo") && more) playdemo = atoi(argv[++i]);
        else if (ieq(a, "-title")) title = 1;
        else if (ieq(a, "-tics") && more) maxtics = atoi(argv[++i]);
        else if (ieq(a, "-hash")) hash = 1;
        else if (ieq(a, "-trace")) { trace_level = 1; if (more && isdigit((unsigned char)argv[i + 1][0])) trace_level = atoi(argv[++i]); }
        else if (ieq(a, "-ppm") && more) ppmdir = argv[++i];
        else if (ieq(a, "-every") && more) every = atoi(argv[++i]);
        else if (ieq(a, "-pathmap") && more) pathmap = argv[++i];
        else if (ieq(a, "-timer") && more) timelimit = atoi(argv[++i]);    // 01 §1.2
        else if (ieq(a, "-avg")) timelimit = 20;
        else { fprintf(stderr, "unknown option %s\n", a); return 2; }
    }
    if (!wad) { fprintf(stderr, "usage: refmodel -iwad <wad> [-gen dir] [-playdemo N | -title] [-tics N] [-hash] [-trace [n]] [-ppm dir -every N]\n"); return 2; }
    if (every < 1) every = 1;

    // ---- boot (01 §1.1) ----
    core_init(gen, wad);
    D_IdentifyVersion(wad);
    D_ApplyDehacked();                       // 15 §1 / 16 §16.2.4
    R_InitData();
    P_InitSwitchList();
    P_InitPicAnims();
    if (ppmdir) R_Init();
    for (int p = 0; p < 4; p++) S(PLAYERP(p), P_INDEX, p);
    S(PLAYERP(0), P_INGAME, 1);              // single computer: player 0 in the game, local player 0
    consoleplayer = displayplayer = 0;
    fprintf(stderr, "refmodel: %s, %s, %s rules\n", wad, is_doom2 ? "Doom II" : "Doom",
            is_ultimate ? "Ultimate Doom" : "1.9");

    // ---- beginning (01 §1.1 step 5) ----
    if (playdemo >= 0) { singledemo = 1; G_DeferedPlayDemo(playdemo); }
    else { (void)title; D_StartTitle(); }   // without other instructions: the title loop

    // ---- tics (01 §3.5, one tic per group) ----
    int tics = 0, first = 1;
    static int32_t px[200000], py[200000]; int np = 0;
    while (!maxtics || tics < maxtics) {
        G_Ticker();
        if (quit_requested) break;
        tics++;
        S_UpdateSounds(gamestate == GS_LEVEL ? G(PLAYERP(consoleplayer), P_MO) : 0);   // 01 §3.5 step 3
        if (!first) {                                                                  // step 4
            D_Display();
            if (ppmdir && gamestate == GS_LEVEL && !(tics % every)) {
                char path[512];
                if (setsizeneeded) R_ExecuteSetViewSize();
                R_RenderPlayerView(PLAYERP(displayplayer));
                snprintf(path, sizeof path, "%s/%06d.ppm", ppmdir, gametic);
                V_WritePPM(path, 0);
            }
        }
        first = 0;
        if (pathmap && gamestate == GS_LEVEL && G(PLAYERP(0), P_MO) && np < 200000) {
            px[np] = G(G(PLAYERP(0), P_MO), MO_X); py[np] = G(G(PLAYERP(0), P_MO), MO_Y); np++; }
        if (hash) printf("%d %d %d %08x\n", gametic, leveltime, prndindex, state_hash());
        if (getenv("HDUMP") && gametic == atoi(getenv("HDUMP"))) { hdump = 1; state_hash(); hdump = 0; }
    }

    if (pathmap) {   // top-down plot: lines gray, path blue->red over time, dead monsters green
        int W = 1024, H = 1024; static uint8_t img[1024*1024*3];
        int32_t x0 = MAXINT, x1 = MININT, y0 = MAXINT, y1 = MININT;
        for (int i = 0; i < numlines; i++) { int32_t l = LINEP(i);
            for (int k = 0; k < 2; k++) { int32_t x = G(l, k ? LN_V2X : LN_V1X) >> 16, y = G(l, k ? LN_V2Y : LN_V1Y) >> 16;
                if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; } }
        double sc = (double)(W - 20) / ((x1 - x0) > (y1 - y0) ? (x1 - x0) : (y1 - y0));
        #define PX(x) (10 + (int)(((x) - x0) * sc))
        #define PY(y) (H - 10 - (int)(((y) - y0) * sc))
        #define PUT(X, Y, r, g, b) do { int _x = (X), _y = (Y); if (_x >= 0 && _x < W && _y >= 0 && _y < H) { uint8_t *q = img + (_y * W + _x) * 3; q[0] = r; q[1] = g; q[2] = b; } } while (0)
        for (int i = 0; i < numlines; i++) { int32_t l = LINEP(i);
            int ax = PX(G(l, LN_V1X) >> 16), ay = PY(G(l, LN_V1Y) >> 16), bx = PX(G(l, LN_V2X) >> 16), by = PY(G(l, LN_V2Y) >> 16);
            int n = abs(bx - ax) > abs(by - ay) ? abs(bx - ax) : abs(by - ay); if (!n) n = 1;
            int c = G(l, LN_SPECIAL) ? 200 : (G(l, LN_FLAGS) & 4) ? 90 : 160;
            for (int t = 0; t <= n; t++) PUT(ax + (bx - ax) * t / n, ay + (by - ay) * t / n, c, c, G(l, LN_SPECIAL) ? 0 : c); }
        for (int i = 0; i < np; i++) { int r = 255 * i / np; PUT(PX(px[i] >> 16), PY(py[i] >> 16), r, 64, 255 - r);
            PUT(PX(px[i] >> 16) + 1, PY(py[i] >> 16), r, 64, 255 - r); }
        for (int32_t th = G(THCAP, TH_NEXT); th != THCAP; th = G(th, TH_NEXT)) if (G(th, TH_KIND) == TK_MOBJ) {
            int f = G(th, MO_FLAGS); int x = PX(G(th, MO_X) >> 16), y = PY(G(th, MO_Y) >> 16);
            if (f & MF_COUNTS_AS_KILL) for (int d = -2; d <= 2; d++) { if (G(th, MO_HEALTH) > 0) { PUT(x + d, y, 255, 0, 0); PUT(x, y + d, 255, 0, 0); } else { PUT(x + d, y + d, 0, 255, 0); PUT(x + d, y - d, 0, 255, 0); } } }
        FILE *o = fopen(pathmap, "wb"); fprintf(o, "P6 %d %d 255\n", W, H); fwrite(img, 1, sizeof img, o); fclose(o);
    }
    // ---- summary ----
    int32_t pl = PLAYERP(0), mo = G(pl, P_MO);
    printf("tics %d, ended: %s, gametic %d, gamestate %s, map E%dM%d (gamemap %d), levels completed %d%s\n",
           tics, quit_reason, gametic, gsname(gamestate), gameepisode, gamemap, gamemap, levels_completed,
           levels_completed ? " (level exited)" : "");
    if (mo) printf("player 0: x %d y %d z %d (%.3f, %.3f, %.3f) angle %08x health %d kills %d items %d secrets %d\n",
                   G(mo, MO_X), G(mo, MO_Y), G(mo, MO_Z), G(mo, MO_X) / 65536.0, G(mo, MO_Y) / 65536.0, G(mo, MO_Z) / 65536.0,
                   F(mo, MO_ANGLE), G(pl, P_HEALTH), G(pl, P_KILLCOUNT), G(pl, P_ITEMCOUNT), G(pl, P_SECRETCOUNT));
    else printf("player 0: no body, health %d kills %d\n", G(pl, P_HEALTH), G(pl, P_KILLCOUNT));
    printf("prndindex %d rndindex %d hash %08x\n", prndindex, rndindex, state_hash());
    return 0;
}
