// core.c -- C reference model core: memory, WAD, tables, math, random, thinker pool. GPLv2.
#include "core.h"
#include <stdarg.h>

uint32_t *M;
int32_t trig[14336], tantoangle[2049];
uint8_t rndtable[256];
int32_t states[NUMSTATES][8];
int32_t mobjinfo[NUMMOBJTYPES][32];
int32_t weaponinfo[9][8];
uint32_t sprnames[NUMSPRITES];
int32_t sfxinfo[NUMSFX][8];
uint32_t musicnames[NUMMUSIC][2];
uint32_t switchnames[NUMSWITCHES][8];
int32_t animdefs[NUMANIMS][8];
uint8_t textrom[TEXTS_BYTES];
uint8_t gammatab[5][256];
int prndindex, rndindex;
int32_t numlumps;
uint32_t wad_dir;
int trace_level;

void I_Error(const char *fmt, ...) {
    va_list ap; va_start(ap, fmt); fprintf(stderr, "FATAL: "); vfprintf(stderr, fmt, ap);
    fprintf(stderr, "\n"); va_end(ap); exit(1);
}

static void readmem(const char *dir, const char *name, void *dst, int n, int bytes) {
    char p[512]; snprintf(p, sizeof p, "%s/%s", dir, name);
    FILE *f = fopen(p, "r"); if (!f) I_Error("cannot open %s", p);
    for (int i = 0; i < n; i++) {
        unsigned long v; if (fscanf(f, "%lx", &v) != 1) I_Error("short %s", p);
        if (bytes == 4) ((uint32_t *)dst)[i] = (uint32_t)v; else ((uint8_t *)dst)[i] = (uint8_t)v;
    }
    fclose(f);
}

void core_init(const char *gendir, const char *wadfile) {
    M = calloc(XM_WORDS, 4);
    FILE *f = fopen(wadfile, "rb"); if (!f) I_Error("no game file %s", wadfile);
    fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
    if (n > (long)G_BASE * 4) I_Error("game file too large");
    if (fread(M, 1, n, f) != (size_t)n) I_Error("read error");
    fclose(f);
    readmem(gendir, "trig.memh", trig, 14336, 4);
    readmem(gendir, "atan.memh", tantoangle, 2049, 4);
    readmem(gendir, "random.memh", rndtable, 256, 1);
    readmem(gendir, "states.memh", states, NUMSTATES * 8, 4);
    readmem(gendir, "mobjinfo.memh", mobjinfo, NUMMOBJTYPES * 32, 4);
    readmem(gendir, "weapons.memh", weaponinfo, 9 * 8, 4);
    readmem(gendir, "sprnames.memh", sprnames, NUMSPRITES, 4);
    readmem(gendir, "sounds.memh", sfxinfo, NUMSFX * 8, 4);
    readmem(gendir, "music.memh", musicnames, NUMMUSIC * 2, 4);
    readmem(gendir, "switches.memh", switchnames, NUMSWITCHES * 8, 4);
    readmem(gendir, "anims.memh", animdefs, NUMANIMS * 8, 4);
    readmem(gendir, "texts.memh", textrom, TEXTS_BYTES, 1);
    readmem(gendir, "gamma.memh", gammatab, 5 * 256, 1);
    if (R32(0) != 0x44415749 && R32(0) != 0x44415750) I_Error("not a WAD");
    numlumps = R32(4); wad_dir = R32(8);
}

// ---------------- math ----------------
int32_t FixedMul(int32_t a, int32_t b) { return (int32_t)(((int64_t)a * b) >> 16); }
int32_t FixedDiv(int32_t a, int32_t b) {
    int32_t aa = a < 0 ? -(uint32_t)a : a, ab = b < 0 ? -(uint32_t)b : b;   // size (MININT stays)
    if ((aa >> 14) >= ab) return ((a ^ b) < 0) ? MININT : MAXINT;
    if (b == 0) I_Error("FixedDiv: division by zero");
    int64_t q = ((int64_t)a * 65536) / b;      // C truncates toward zero
    return (int32_t)q;
}
static int SlopeDiv(uint32_t num, uint32_t den) {
    if (den < 512) return 2048;
    uint32_t ans = (num << 3) / (den >> 8);
    return ans <= 2048 ? ans : 2048;
}
angle_t R_PointToAngle2(fixed_t x1, fixed_t y1, fixed_t x, fixed_t y) {
    x = (int32_t)((uint32_t)x - (uint32_t)x1); y = (int32_t)((uint32_t)y - (uint32_t)y1);
    if (!x && !y) return 0;
    if (x >= 0) {
        if (y >= 0) {
            if (x > y) return tantoangle[SlopeDiv(y, x)];
            else return ANG90 - 1 - tantoangle[SlopeDiv(x, y)];
        } else {
            y = -(uint32_t)y;
            if (x > y) return -(uint32_t)tantoangle[SlopeDiv(y, x)];
            else return ANG270 + tantoangle[SlopeDiv(x, y)];
        }
    } else {
        x = -(uint32_t)x;
        if (y >= 0) {
            if (x > y) return ANG180 - 1 - tantoangle[SlopeDiv(y, x)];
            else return ANG90 + tantoangle[SlopeDiv(x, y)];
        } else {
            y = -(uint32_t)y;
            if (x > y) return ANG180 + tantoangle[SlopeDiv(y, x)];
            else return ANG270 - 1 - tantoangle[SlopeDiv(x, y)];
        }
    }
}
fixed_t P_AproxDistance(fixed_t dx, fixed_t dy) {
    dx = dx < 0 ? -(uint32_t)dx : dx; dy = dy < 0 ? -(uint32_t)dy : dy;
    if (dx < dy) return (int32_t)((uint32_t)dx + (uint32_t)dy - (uint32_t)(dx >> 1));
    return (int32_t)((uint32_t)dx + (uint32_t)dy - (uint32_t)(dy >> 1));
}
int P_Random(void) { prndindex = (prndindex + 1) & 0xff; return rndtable[prndindex]; }
int M_Random(void) { rndindex = (rndindex + 1) & 0xff; return rndtable[rndindex]; }
void M_ClearRandom(void) { rndindex = prndindex = 0; }

// ---------------- WAD ----------------
uint32_t upcase_word(uint32_t w) {
    uint32_t r = 0;
    for (int i = 0; i < 4; i++) { uint32_t c = (w >> (8 * i)) & 0xff; if (c >= 'a' && c <= 'z') c -= 32; r |= c << (8 * i); }
    return r;
}
void name8_at(uint32_t ba, uint32_t *n0, uint32_t *n1) {
    uint8_t b[8]; int z = 0;
    for (int i = 0; i < 8; i++) { uint8_t c = z ? 0 : RB(ba + i); if (!c) z = 1; if (c >= 'a' && c <= 'z') c -= 32; b[i] = c; }
    *n0 = b[0] | b[1] << 8 | b[2] << 16 | (uint32_t)b[3] << 24; *n1 = b[4] | b[5] << 8 | b[6] << 16 | (uint32_t)b[7] << 24;
}
void name8(const char *s, uint32_t *n0, uint32_t *n1) {
    uint8_t b[8] = {0}; for (int i = 0; i < 8 && s[i]; i++) b[i] = (s[i] >= 'a' && s[i] <= 'z') ? s[i] - 32 : s[i];
    *n0 = b[0] | b[1] << 8 | b[2] << 16 | (uint32_t)b[3] << 24; *n1 = b[4] | b[5] << 8 | b[6] << 16 | (uint32_t)b[7] << 24;
}
void W_LumpName(int l, uint32_t *n0, uint32_t *n1) { name8_at(wad_dir + 16 * l + 8, n0, n1); }
uint32_t W_LumpPos(int l) { return R32(wad_dir + 16 * l); }
int32_t W_LumpLen(int l) { return R32(wad_dir + 16 * l + 4); }
int W_CheckNumForName(uint32_t n0, uint32_t n1) {
    n0 = upcase_word(n0); n1 = upcase_word(n1);
    for (int l = numlumps - 1; l >= 0; l--) { uint32_t a, b; W_LumpName(l, &a, &b); if (a == n0 && b == n1) return l; }
    return -1;
}
int W_GetNumForName(uint32_t n0, uint32_t n1) {
    int l = W_CheckNumForName(n0, n1);
    if (l < 0) { char s[9] = {0}; memcpy(s, &n0, 4); memcpy(s + 4, &n1, 4); I_Error("W_GetNumForName: %s not found", s); }
    return l;
}

// ---------------- thinkers ----------------
static int32_t pool_next;   // next slot index to try
void P_InitThinkers(void) {
    S(THCAP, TH_PREV, THCAP); S(THCAP, TH_NEXT, THCAP);
    memset(&M[POOL_BASE], 0, (size_t)POOL_SLOTS << SLOT_SHIFT << 2);
    pool_next = 1;   // slot 0 never used, so a pointer is never POOL_BASE+0... (kept simple)
}
int32_t TH_Alloc(void) {
    for (int n = 0; n < POOL_SLOTS; n++) {
        int32_t s = pool_next; pool_next = (pool_next + 1) & (POOL_SLOTS - 1); if (!pool_next) pool_next = 1;
        int32_t a = POOL_BASE + (s << SLOT_SHIFT);
        if (G(a, TH_KIND) == TK_FREE) { memset(&M[a], 0, 4 << SLOT_SHIFT); return a; }
    }
    I_Error("thinker pool full");
}
void P_AddThinker(int32_t th) {
    int32_t last = G(THCAP, TH_PREV);
    S(last, TH_NEXT, th); S(th, TH_PREV, last); S(th, TH_NEXT, THCAP); S(THCAP, TH_PREV, th);
}
void P_RemoveThinker(int32_t th) { S(th, TH_KIND, TK_REMOVED); }
